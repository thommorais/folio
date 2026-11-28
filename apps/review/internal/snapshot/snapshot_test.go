package snapshot

import (
	"context"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

func git(t *testing.T, dir string, args ...string) string {
	t.Helper()
	cmd := exec.Command("git", args...)
	cmd.Dir = dir
	cmd.Env = append(os.Environ(),
		"GIT_AUTHOR_NAME=t", "GIT_AUTHOR_EMAIL=t@example.com",
		"GIT_COMMITTER_NAME=t", "GIT_COMMITTER_EMAIL=t@example.com",
		"GIT_CONFIG_GLOBAL=/dev/null", "GIT_CONFIG_SYSTEM=/dev/null",
	)
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("git %v: %v\n%s", args, err, out)
	}
	return strings.TrimSpace(string(out))
}

func write(t *testing.T, dir, name, body string) {
	t.Helper()
	path := filepath.Join(dir, name)
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(path, []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
}

func repo(t *testing.T) (dir, base string) {
	t.Helper()
	dir = t.TempDir()
	git(t, dir, "init", "-q", "-b", "main")
	write(t, dir, "a.go", "package a\n")
	write(t, dir, "old.go", "package a\n\nfunc Old() {}\n")
	write(t, dir, "gone.go", "package a\n\nfunc Gone() {}\n")
	write(t, dir, "certs/server.pem", "v1\n")
	git(t, dir, "add", ".")
	git(t, dir, "commit", "-q", "-m", "base")
	return dir, git(t, dir, "rev-parse", "HEAD")
}

func capture(t *testing.T, dir, base string) Snapshot {
	t.Helper()
	s, err := Capture(context.Background(), dir, base, DefaultExclude)
	if err != nil {
		t.Fatal(err)
	}
	return s
}

func TestCaptureLeavesStatusStashAndIndexUnchanged(t *testing.T) {
	dir, base := repo(t)
	write(t, dir, "a.go", "package a\n\nfunc A() {}\n")
	git(t, dir, "add", "a.go")
	write(t, dir, "a.go", "package a\n\nfunc A() { _ = 1 }\n")
	write(t, dir, "new.go", "package a\n")
	status, stash := git(t, dir, "status", "--porcelain"), git(t, dir, "stash", "list")
	index, _ := os.ReadFile(filepath.Join(dir, ".git", "index"))

	capture(t, dir, base)

	after, _ := os.ReadFile(filepath.Join(dir, ".git", "index"))
	if git(t, dir, "status", "--porcelain") != status || git(t, dir, "stash", "list") != stash || string(after) != string(index) {
		t.Fatal("capture changed the worktree, the stash or the index")
	}
}

func TestCaptureRecordsCommitsRenamesDeletionsAndUntrackedFiles(t *testing.T) {
	dir, base := repo(t)
	write(t, dir, "b.go", "package a\n")
	git(t, dir, "add", "b.go")
	git(t, dir, "commit", "-q", "-m", "head")
	head := git(t, dir, "rev-parse", "HEAD")
	git(t, dir, "mv", "old.go", "renamed.go")
	git(t, dir, "rm", "-q", "gone.go")
	write(t, dir, "new.go", "package a\n")

	s := capture(t, dir, "main~1")

	if s.Base != base || s.Head != head {
		t.Fatalf("base %s head %s", s.Base, s.Head)
	}
	if !slices.Equal(s.Renames, []Rename{{From: "old.go", To: "renamed.go"}}) || !slices.Equal(s.Deletions, []string{"gone.go"}) {
		t.Fatalf("renames %v deletions %v", s.Renames, s.Deletions)
	}
	if len(s.Untracked) != 1 || s.Untracked[0].Path != "new.go" || !strings.HasPrefix(s.Untracked[0].Hash, "sha256:") {
		t.Fatalf("untracked %v", s.Untracked)
	}
	if !strings.HasPrefix(s.DiffHash, "sha256:") || !strings.HasPrefix(s.ID(), "snap_") {
		t.Fatalf("diff hash %q id %q", s.DiffHash, s.ID())
	}
}

func TestATrackedChangeAfterCaptureChangesTheID(t *testing.T) {
	dir, base := repo(t)
	write(t, dir, "a.go", "package a\n\nfunc A() {}\n")
	before := capture(t, dir, base)

	write(t, dir, "a.go", "package a\n\nfunc A() { _ = 2 }\n")

	if capture(t, dir, base).ID() == before.ID() {
		t.Fatal("the ID did not change")
	}
}

func TestACommitAfterCaptureChangesTheID(t *testing.T) {
	dir, base := repo(t)
	write(t, dir, "a.go", "package a\n\nfunc A() {}\n")
	before := capture(t, dir, base)

	git(t, dir, "commit", "-q", "-am", "next")

	if capture(t, dir, base).ID() == before.ID() {
		t.Fatal("the ID did not change")
	}
}

func TestAnUntrackedChangeAfterCaptureChangesTheID(t *testing.T) {
	dir, base := repo(t)
	write(t, dir, "new.go", "package a\n")
	before := capture(t, dir, base)

	write(t, dir, "new.go", "package a\n\nvar X = 1\n")

	if capture(t, dir, base).ID() == before.ID() {
		t.Fatal("the ID did not change")
	}
}

func TestTheSameStateGivesTheSameID(t *testing.T) {
	dir, base := repo(t)
	write(t, dir, "a.go", "package a\n\nfunc A() {}\n")
	write(t, dir, "new.go", "package a\n")

	first, second := capture(t, dir, base), capture(t, dir, base)

	if first.ID() != second.ID() {
		t.Fatal("the ID changed with no change")
	}
}

func TestSecretFilesAreExcludedListedAndLeftOutOfTheID(t *testing.T) {
	dir, base := repo(t)
	write(t, dir, ".env", "TOKEN=one\n")
	write(t, dir, "certs/server.pem", "v2\n")
	before := capture(t, dir, base)

	if !slices.Equal(before.Excluded, []string{".env", "certs/server.pem"}) || len(before.Untracked) != 0 {
		t.Fatalf("excluded %v untracked %v", before.Excluded, before.Untracked)
	}
	write(t, dir, ".env", "TOKEN=two\n")
	write(t, dir, "certs/server.pem", "v3\n")
	if capture(t, dir, base).ID() != before.ID() {
		t.Fatal("a change to an excluded file changed the ID")
	}
}

func TestCaptureRefusesAnUnknownBase(t *testing.T) {
	dir, _ := repo(t)

	_, err := Capture(context.Background(), dir, "no-such-ref", DefaultExclude)

	if err == nil || !strings.Contains(err.Error(), "no-such-ref") {
		t.Fatalf("err %v", err)
	}
}

func TestDiffGivesTheTrackedChangeTheSnapshotHashesWithoutSecrets(t *testing.T) {
	dir, base := repo(t)
	write(t, dir, "a.go", "package a\n\nfunc A() {}\n")
	write(t, dir, "certs/server.pem", "v2\n")

	diff, err := Diff(context.Background(), dir, base, DefaultExclude)

	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(diff, "+func A() {}") || strings.Contains(diff, "server.pem") {
		t.Fatalf("diff %q", diff)
	}
	if hash([]byte(diff)) != capture(t, dir, base).DiffHash {
		t.Fatal("the diff is not the one the snapshot hashes")
	}
}
