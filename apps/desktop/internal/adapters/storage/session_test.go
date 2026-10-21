package storage_test

import (
	"path/filepath"
	"testing"

	"folio/desktop/internal/adapters/storage"
	"folio/desktop/internal/domain"
)

func TestSessionRoundTrip(t *testing.T) {
	path := filepath.Join(t.TempDir(), "nested", "session.json")
	store := storage.NewSessionFile(path)

	want := domain.Session{URL: "https://folio.example", Token: "t", Email: "a@b.c", Name: "A"}
	if err := store.Save(want); err != nil {
		t.Fatalf("Save: %v", err)
	}
	if store.Token() != "t" {
		t.Fatalf("Token = %q", store.Token())
	}

	got, err := storage.NewSessionFile(path).Load()
	if err != nil {
		t.Fatalf("Load: %v", err)
	}
	if got != want {
		t.Fatalf("got %+v, want %+v", got, want)
	}
}

func TestSessionClear(t *testing.T) {
	path := filepath.Join(t.TempDir(), "session.json")
	store := storage.NewSessionFile(path)
	_ = store.Save(domain.Session{URL: "u", Token: "t"})

	if err := store.Clear(); err != nil {
		t.Fatalf("Clear: %v", err)
	}
	if store.Token() != "" {
		t.Fatal("token survived Clear")
	}
	if _, err := storage.NewSessionFile(path).Load(); err == nil {
		t.Fatal("Load after Clear succeeded")
	}
	if err := store.Clear(); err != nil {
		t.Fatalf("second Clear: %v", err)
	}
}

func TestTokenLoadsFromDisk(t *testing.T) {
	path := filepath.Join(t.TempDir(), "session.json")
	_ = storage.NewSessionFile(path).Save(domain.Session{URL: "u", Token: "t"})

	if got := storage.NewSessionFile(path).Token(); got != "t" {
		t.Fatalf("Token = %q", got)
	}
}
