package app_test

import (
	"context"
	"errors"
	"testing"

	"folio/desktop/internal/app"
	"folio/desktop/internal/domain"
)

const baseURL = "https://folio.example"

func TestRestoreReturnsStoredSessionForSameURL(t *testing.T) {
	store := &fakeStore{session: domain.Session{URL: baseURL, Token: "t"}}
	auth := app.NewAuthService(baseURL, &fakeGateway{}, store)

	got, err := auth.Restore(context.Background())
	if err != nil {
		t.Fatalf("Restore: %v", err)
	}
	if got.Token != "t" {
		t.Fatalf("token = %q, want t", got.Token)
	}
}

func TestRestoreRejectsSessionFromAnotherURL(t *testing.T) {
	store := &fakeStore{session: domain.Session{URL: "https://other.example", Token: "t"}}
	auth := app.NewAuthService(baseURL, &fakeGateway{}, store)

	if _, err := auth.Restore(context.Background()); !errors.Is(err, domain.ErrUnauthenticated) {
		t.Fatalf("err = %v, want ErrUnauthenticated", err)
	}
}

func TestRestoreWithoutStoredSession(t *testing.T) {
	store := &fakeStore{loadErr: errors.New("missing")}
	auth := app.NewAuthService(baseURL, &fakeGateway{}, store)

	if _, err := auth.Restore(context.Background()); !errors.Is(err, domain.ErrUnauthenticated) {
		t.Fatalf("err = %v, want ErrUnauthenticated", err)
	}
}

func TestSignInPersistsSessionBoundToURL(t *testing.T) {
	gateway := &fakeGateway{session: domain.Session{Token: "t", Email: "a@b.c"}}
	store := &fakeStore{}
	auth := app.NewAuthService(baseURL, gateway, store)

	got, err := auth.SignIn(context.Background(), "  a@b.c ", "secret")
	if err != nil {
		t.Fatalf("SignIn: %v", err)
	}
	if gateway.identity != "a@b.c" || gateway.password != "secret" {
		t.Fatalf("gateway got %q/%q", gateway.identity, gateway.password)
	}
	if got.URL != baseURL || store.session.URL != baseURL || store.session.Token != "t" {
		t.Fatalf("session = %+v, stored = %+v", got, store.session)
	}
}

func TestSignInRequiresCredentials(t *testing.T) {
	gateway := &fakeGateway{}
	auth := app.NewAuthService(baseURL, gateway, &fakeStore{})

	for _, tc := range []struct{ identity, password string }{{"", "x"}, {"  ", "x"}, {"a@b.c", ""}} {
		if _, err := auth.SignIn(context.Background(), tc.identity, tc.password); !errors.Is(err, domain.ErrInvalidInput) {
			t.Fatalf("SignIn(%q, %q) err = %v, want ErrInvalidInput", tc.identity, tc.password, err)
		}
	}
	if gateway.identity != "" {
		t.Fatal("gateway called with invalid input")
	}
}

func TestSignInDoesNotPersistOnFailure(t *testing.T) {
	gateway := &fakeGateway{err: domain.ErrUnauthenticated}
	store := &fakeStore{}
	auth := app.NewAuthService(baseURL, gateway, store)

	if _, err := auth.SignIn(context.Background(), "a@b.c", "bad"); !errors.Is(err, domain.ErrUnauthenticated) {
		t.Fatalf("err = %v", err)
	}
	if store.session.Valid() {
		t.Fatal("session persisted after failed login")
	}
}

func TestSignOutClearsStore(t *testing.T) {
	store := &fakeStore{session: domain.Session{URL: baseURL, Token: "t"}}
	auth := app.NewAuthService(baseURL, &fakeGateway{}, store)

	if err := auth.SignOut(context.Background()); err != nil {
		t.Fatalf("SignOut: %v", err)
	}
	if !store.cleared {
		t.Fatal("store not cleared")
	}
}
