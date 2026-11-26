package snapshot

import (
	"context"
	"errors"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
)

var ErrStale = errors.New("the code changed after the snapshot")

func Copy(ctx context.Context, dir string, s Snapshot, dest string, exclude []string) (err error) {
	if entries, err := os.ReadDir(dest); err == nil && len(entries) > 0 {
		return fmt.Errorf("the copy folder %s is not empty", dest)
	}
	if err := fresh(ctx, dir, s, exclude); err != nil {
		return err
	}
	if err := os.MkdirAll(dest, 0o700); err != nil {
		return err
	}
	defer func() {
		if err != nil {
			os.RemoveAll(dest)
		}
	}()
	root, err := run(ctx, dir, nil, "rev-parse", "--show-toplevel")
	if err != nil {
		return err
	}
	root = strings.TrimSpace(root)

	scratch, err := os.MkdirTemp("", "folio-review-index-")
	if err != nil {
		return err
	}
	defer os.RemoveAll(scratch)
	index := []string{"GIT_INDEX_FILE=" + filepath.Join(scratch, "index")}
	if _, err := run(ctx, root, index, "read-tree", s.Head); err != nil {
		return err
	}
	if _, err := run(ctx, root, index, "checkout-index", "--all", "--force", "--prefix="+dest+string(filepath.Separator)); err != nil {
		return err
	}

	changed, err := run(ctx, root, nil, "diff", "--name-only", "-z", "--no-renames", "--no-ext-diff", "HEAD")
	if err != nil {
		return err
	}
	paths := strings.Split(strings.TrimSuffix(changed, "\x00"), "\x00")
	for _, f := range s.Untracked {
		paths = append(paths, f.Path)
	}
	for _, file := range paths {
		if file == "" {
			continue
		}
		if err := mirror(filepath.Join(root, file), filepath.Join(dest, file)); err != nil {
			return err
		}
	}

	if err := filepath.WalkDir(dest, func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() || !secret(path, exclude) {
			return err
		}
		return os.Remove(path)
	}); err != nil {
		return err
	}
	return fresh(ctx, dir, s, exclude)
}

func fresh(ctx context.Context, dir string, s Snapshot, exclude []string) error {
	now, err := Capture(ctx, dir, s.Base, exclude)
	if err != nil {
		return err
	}
	if now.ID() != s.ID() {
		return fmt.Errorf("%w: snapshot %s is now %s", ErrStale, s.ID(), now.ID())
	}
	return nil
}

func mirror(from, to string) error {
	info, err := os.Lstat(from)
	if errors.Is(err, fs.ErrNotExist) {
		err := os.Remove(to)
		if errors.Is(err, fs.ErrNotExist) {
			return nil
		}
		return err
	}
	if err != nil {
		return err
	}
	if err := os.MkdirAll(filepath.Dir(to), 0o700); err != nil {
		return err
	}
	os.Remove(to)
	if info.Mode()&fs.ModeSymlink != 0 {
		target, err := os.Readlink(from)
		if err != nil {
			return err
		}
		return os.Symlink(target, to)
	}
	data, err := os.ReadFile(from)
	if err != nil {
		return err
	}
	return os.WriteFile(to, data, info.Mode().Perm())
}
