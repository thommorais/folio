package snapshot

import (
	"bytes"
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io/fs"
	"os"
	"os/exec"
	"path"
	"path/filepath"
	"slices"
	"strings"
)

var DefaultExclude = []string{".env", ".env.*", "*.pem", "*.key", "*.p12", "*.pfx", "id_rsa", "id_ecdsa", "id_ed25519"}

type File struct {
	Path string `json:"path"`
	Hash string `json:"hash"`
}

type Rename struct {
	From string `json:"from"`
	To   string `json:"to"`
}

type Snapshot struct {
	Base      string   `json:"base"`
	Head      string   `json:"head"`
	DiffHash  string   `json:"diff_hash"`
	Untracked []File   `json:"untracked,omitempty"`
	Renames   []Rename `json:"renames,omitempty"`
	Deletions []string `json:"deletions,omitempty"`
	Excluded  []string `json:"excluded,omitempty"`
}

func (s Snapshot) ID() string {
	data, _ := json.Marshal(s)
	sum := sha256.Sum256(data)
	return "snap_" + hex.EncodeToString(sum[:8])
}

func Capture(ctx context.Context, dir, base string, exclude []string) (Snapshot, error) {
	root, err := run(ctx, dir, nil, "rev-parse", "--show-toplevel")
	if err != nil {
		return Snapshot{}, err
	}
	root = strings.TrimSpace(root)
	var s Snapshot
	if s.Base, err = run(ctx, root, nil, "rev-parse", "--verify", "--quiet", base+"^{commit}"); err != nil {
		return Snapshot{}, fmt.Errorf("the base %q is not a commit in %s", base, root)
	}
	if s.Head, err = run(ctx, root, nil, "rev-parse", "--verify", "HEAD^{commit}"); err != nil {
		return Snapshot{}, err
	}
	s.Base, s.Head = strings.TrimSpace(s.Base), strings.TrimSpace(s.Head)

	status, err := run(ctx, root, nil, "diff", "--name-status", "-z", "-M", "--no-ext-diff", s.Base)
	if err != nil {
		return Snapshot{}, err
	}
	fields := strings.Split(strings.TrimSuffix(status, "\x00"), "\x00")
	for i := 0; i+1 < len(fields); i += 2 {
		code, file := fields[i], fields[i+1]
		switch {
		case strings.HasPrefix(code, "R") && i+2 < len(fields):
			to := fields[i+2]
			i++
			if secret(file, exclude) || secret(to, exclude) {
				s.Excluded = append(s.Excluded, file, to)
				continue
			}
			s.Renames = append(s.Renames, Rename{From: file, To: to})
		case secret(file, exclude):
			s.Excluded = append(s.Excluded, file)
		case code == "D":
			s.Deletions = append(s.Deletions, file)
		}
	}

	diff, err := Diff(ctx, root, s.Base, exclude)
	if err != nil {
		return Snapshot{}, err
	}
	s.DiffHash = hash([]byte(diff))

	others, err := run(ctx, root, nil, "ls-files", "--others", "--exclude-standard", "-z")
	if err != nil {
		return Snapshot{}, err
	}
	for file := range strings.SplitSeq(strings.TrimSuffix(others, "\x00"), "\x00") {
		if file == "" {
			continue
		}
		if secret(file, exclude) {
			s.Excluded = append(s.Excluded, file)
			continue
		}
		content, err := read(filepath.Join(root, file))
		if err != nil {
			return Snapshot{}, err
		}
		s.Untracked = append(s.Untracked, File{Path: file, Hash: hash(content)})
	}

	slices.Sort(s.Excluded)
	s.Excluded = slices.Compact(s.Excluded)
	slices.SortFunc(s.Untracked, func(a, b File) int { return strings.Compare(a.Path, b.Path) })
	return s, nil
}

func Diff(ctx context.Context, dir, base string, exclude []string) (string, error) {
	root, err := run(ctx, dir, nil, "rev-parse", "--show-toplevel")
	if err != nil {
		return "", err
	}
	args := []string{"diff", "--binary", "--no-ext-diff", "--no-textconv", "--no-color", "-M", base, "--", "."}
	for _, p := range exclude {
		args = append(args, ":(exclude,glob)**/"+p)
	}
	return run(ctx, strings.TrimSpace(root), nil, args...)
}

func secret(file string, exclude []string) bool {
	name := path.Base(file)
	for _, p := range exclude {
		if ok, _ := path.Match(p, name); ok {
			return true
		}
	}
	return false
}

func read(file string) ([]byte, error) {
	info, err := os.Lstat(file)
	if err != nil {
		return nil, err
	}
	if info.Mode()&fs.ModeSymlink != 0 {
		target, err := os.Readlink(file)
		return []byte("symlink:" + target), err
	}
	return os.ReadFile(file)
}

func hash(data []byte) string {
	sum := sha256.Sum256(data)
	return "sha256:" + hex.EncodeToString(sum[:])
}

func run(ctx context.Context, dir string, env []string, args ...string) (string, error) {
	cmd := exec.CommandContext(ctx, "git", args...)
	cmd.Dir = dir
	cmd.Env = append(append(os.Environ(), "GIT_OPTIONAL_LOCKS=0"), env...)
	var stdout, stderr bytes.Buffer
	cmd.Stdout, cmd.Stderr = &stdout, &stderr
	if err := cmd.Run(); err != nil {
		return "", fmt.Errorf("git %s: %w: %s", args[0], err, strings.TrimSpace(stderr.String()))
	}
	return stdout.String(), nil
}
