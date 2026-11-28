package snapshot

import (
	"context"
	"errors"
	"os"
	"path/filepath"
	"testing"
)

func exists(dir, name string) bool {
	_, err := os.Lstat(filepath.Join(dir, name))
	return err == nil
}

func content(t *testing.T, dir, name string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(dir, name))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestCopyHoldsTheSnapshotState(t *testing.T) {
	dir, base := repo(t)
	write(t, dir, "a.go", "package a\n\nfunc Staged() {}\n")
	git(t, dir, "add", "a.go")
	write(t, dir, "a.go", "package a\n\nfunc Unstaged() {}\n")
	git(t, dir, "mv", "old.go", "renamed.go")
	git(t, dir, "rm", "-q", "gone.go")
	write(t, dir, "pkg/new.go", "package pkg\n")
	s := capture(t, dir, base)
	dest := filepath.Join(t.TempDir(), "copy")

	if err := Copy(context.Background(), dir, s, dest, DefaultExclude); err != nil {
		t.Fatal(err)
	}

	if content(t, dest, "a.go") != "package a\n\nfunc Unstaged() {}\n" || content(t, dest, "pkg/new.go") != "package pkg\n" {
		t.Fatal("the copy does not hold the worktree content")
	}
	if !exists(dest, "renamed.go") || exists(dest, "old.go") || exists(dest, "gone.go") || exists(dest, ".git") {
		t.Fatal("the copy has the wrong files")
	}
}

func TestCopyLeavesOutSecretFiles(t *testing.T) {
	dir, base := repo(t)
	write(t, dir, ".env", "TOKEN=one\n")
	write(t, dir, "certs/server.pem", "v2\n")
	s := capture(t, dir, base)
	dest := filepath.Join(t.TempDir(), "copy")

	if err := Copy(context.Background(), dir, s, dest, DefaultExclude); err != nil {
		t.Fatal(err)
	}

	if exists(dest, ".env") || exists(dest, "certs/server.pem") {
		t.Fatal("the copy holds a secret file")
	}
}

func TestCopyLeavesTheRepoUnchanged(t *testing.T) {
	dir, base := repo(t)
	write(t, dir, "a.go", "package a\n\nfunc A() {}\n")
	write(t, dir, "new.go", "package a\n")
	s := capture(t, dir, base)
	status, worktrees := git(t, dir, "status", "--porcelain"), git(t, dir, "worktree", "list", "--porcelain")
	index, _ := os.ReadFile(filepath.Join(dir, ".git", "index"))

	if err := Copy(context.Background(), dir, s, filepath.Join(t.TempDir(), "copy"), DefaultExclude); err != nil {
		t.Fatal(err)
	}

	after, _ := os.ReadFile(filepath.Join(dir, ".git", "index"))
	if string(after) != string(index) || git(t, dir, "status", "--porcelain") != status || git(t, dir, "worktree", "list", "--porcelain") != worktrees {
		t.Fatal("the copy changed the repo")
	}
}

func TestCopyRefusesAStaleSnapshot(t *testing.T) {
	dir, base := repo(t)
	s := capture(t, dir, base)
	write(t, dir, "a.go", "package a\n\nfunc Later() {}\n")

	err := Copy(context.Background(), dir, s, filepath.Join(t.TempDir(), "copy"), DefaultExclude)

	if !errors.Is(err, ErrStale) {
		t.Fatalf("err %v", err)
	}
}

func TestCopyRefusesAFolderThatIsNotEmpty(t *testing.T) {
	dir, base := repo(t)
	s := capture(t, dir, base)
	dest := t.TempDir()
	write(t, dest, "keep.txt", "x")

	err := Copy(context.Background(), dir, s, dest, DefaultExclude)

	if err == nil || content(t, dest, "keep.txt") != "x" {
		t.Fatalf("err %v", err)
	}
}
