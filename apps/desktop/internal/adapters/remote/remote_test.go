package remote_test

import (
	"context"
	"encoding/json"
	"errors"
	"net/http"
	"net/http/httptest"
	"testing"
	"time"

	"folio/desktop/internal/adapters/remote"
	"folio/desktop/internal/domain"
)

func TestLoginReturnsSession(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPost || r.URL.Path != "/api/collections/users/auth-with-password" {
			t.Errorf("unexpected %s %s", r.Method, r.URL.Path)
		}
		var body map[string]string
		_ = json.NewDecoder(r.Body).Decode(&body)
		if body["identity"] != "a@b.c" || body["password"] != "pw" {
			t.Errorf("body = %v", body)
		}
		_, _ = w.Write([]byte(`{"token":"tok","record":{"email":"a@b.c","name":"A"}}`))
	}))
	defer server.Close()

	client := remote.New(server.URL, func() string { return "" })
	session, err := client.Login(context.Background(), "a@b.c", "pw")
	if err != nil {
		t.Fatalf("Login: %v", err)
	}
	if session.Token != "tok" || session.Email != "a@b.c" || session.Name != "A" {
		t.Fatalf("session = %+v", session)
	}
}

func TestLoginMapsRejectionToUnauthenticated(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {
		w.WriteHeader(http.StatusBadRequest)
		_, _ = w.Write([]byte(`{"message":"Failed to authenticate."}`))
	}))
	defer server.Close()

	_, err := remote.New(server.URL, func() string { return "" }).Login(context.Background(), "a@b.c", "bad")
	if !errors.Is(err, domain.ErrUnauthenticated) {
		t.Fatalf("err = %v, want ErrUnauthenticated", err)
	}
}

func TestListProjectsSendsTokenAndDecodes(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path != "/api/folio/projects" || r.URL.Query().Get("archived") != "true" {
			t.Errorf("unexpected %s", r.URL)
		}
		if r.Header.Get("Authorization") != "tok" {
			t.Errorf("Authorization = %q", r.Header.Get("Authorization"))
		}
		_, _ = w.Write([]byte(`{"projects":[{"id":"1","ref":"p1","slug":"web","name":"Web","archived":false,
			"members":[{"user_id":"u","email":"a@b.c","role":"owner"}],
			"created_at":"2026-01-02T03:04:05Z","updated_at":"2026-01-03T03:04:05Z"}]}`))
	}))
	defer server.Close()

	projects, err := remote.New(server.URL, func() string { return "tok" }).List(context.Background(), true)
	if err != nil {
		t.Fatalf("List: %v", err)
	}
	if len(projects) != 1 {
		t.Fatalf("got %d projects", len(projects))
	}
	p := projects[0]
	if p.Slug != "web" || p.Members[0].Role != domain.RoleOwner {
		t.Fatalf("project = %+v", p)
	}
	if !p.CreatedAt.Equal(time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)) {
		t.Fatalf("CreatedAt = %v", p.CreatedAt)
	}
}

func TestListProjectsWithoutTokenIsUnauthenticated(t *testing.T) {
	_, err := remote.New("http://unused.invalid", func() string { return "" }).List(context.Background(), false)
	if !errors.Is(err, domain.ErrUnauthenticated) {
		t.Fatalf("err = %v, want ErrUnauthenticated", err)
	}
}

func TestStatusMapping(t *testing.T) {
	for status, want := range map[int]error{
		http.StatusUnauthorized: domain.ErrUnauthenticated,
		http.StatusNotFound:     domain.ErrNotFound,
		http.StatusBadRequest:   domain.ErrInvalidInput,
	} {
		server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {
			w.WriteHeader(status)
			_, _ = w.Write([]byte(`{"message":"nope"}`))
		}))
		_, err := remote.New(server.URL, func() string { return "tok" }).List(context.Background(), false)
		server.Close()
		if !errors.Is(err, want) {
			t.Fatalf("status %d: err = %v, want %v", status, err, want)
		}
	}
}

func TestTransportFailureIsUnreachable(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(http.ResponseWriter, *http.Request) {}))
	url := server.URL
	server.Close()

	_, err := remote.New(url, func() string { return "" }).Login(context.Background(), "a@b.c", "pw")
	if !errors.Is(err, domain.ErrUnreachable) {
		t.Fatalf("err = %v, want ErrUnreachable", err)
	}
}

func TestDirectoryDecodes(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		switch r.URL.Path {
		case "/api/folio/clients":
			_, _ = w.Write([]byte(`{"clients":[{"id":"c1","slug":"acme","name":"Acme","descr":"d",
				"created_at":"2026-01-02T03:04:05Z","updated_at":"2026-01-03T03:04:05Z"}]}`))
		case "/api/folio/domains":
			_, _ = w.Write([]byte(`{"domains":[{"id":"d1","client_id":"c1","client_slug":"acme","slug":"web","name":"Web",
				"members":[{"user_id":"u","name":"A","role":"editor"}],"updated_at":"2026-01-03T03:04:05Z"}]}`))
		default:
			t.Errorf("unexpected %s", r.URL.Path)
		}
	}))
	defer server.Close()

	client := remote.New(server.URL, func() string { return "tok" })
	clients, err := client.Clients(context.Background())
	if err != nil || len(clients) != 1 || clients[0].Slug != "acme" || clients[0].Descr != "d" {
		t.Fatalf("Clients = %+v, %v", clients, err)
	}
	domains, err := client.Domains(context.Background())
	if err != nil || len(domains) != 1 {
		t.Fatalf("Domains = %+v, %v", domains, err)
	}
	d := domains[0]
	if d.ClientID != "c1" || d.ClientSlug != "acme" || d.Members[0].Role != domain.RoleEditor || d.UpdatedAt.IsZero() {
		t.Fatalf("domain = %+v", d)
	}
}

func TestProjectCarriesDomainAndRole(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {
		_, _ = w.Write([]byte(`{"projects":[{"id":"1","domain_id":"d1","role":"viewer","slug":"p","name":"P"}]}`))
	}))
	defer server.Close()

	projects, err := remote.New(server.URL, func() string { return "tok" }).List(context.Background(), false)
	if err != nil || projects[0].DomainID != "d1" || projects[0].Role != domain.RoleViewer {
		t.Fatalf("projects = %+v, %v", projects, err)
	}
}
