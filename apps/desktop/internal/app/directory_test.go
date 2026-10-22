package app_test

import (
	"context"
	"errors"
	"testing"

	"folio/desktop/internal/app"
	"folio/desktop/internal/domain"
)

func TestDirectoryDelegates(t *testing.T) {
	repo := &fakeDirectory{
		clients: []domain.Client{{Slug: "acme"}},
		domains: []domain.Domain{{Slug: "web"}, {Slug: "ops"}},
	}
	directory := app.NewDirectoryService(repo)

	clients, err := directory.Clients(context.Background())
	if err != nil || len(clients) != 1 {
		t.Fatalf("Clients = %v, %v", clients, err)
	}
	domains, err := directory.Domains(context.Background())
	if err != nil || len(domains) != 2 {
		t.Fatalf("Domains = %v, %v", domains, err)
	}
}

func TestDirectoryCachesUntilForgotten(t *testing.T) {
	repo := &fakeDirectory{clients: []domain.Client{{Slug: "acme"}}, domains: []domain.Domain{{Slug: "web"}}}
	directory := app.NewDirectoryService(repo)
	ctx := context.Background()

	for range 2 {
		_, _ = directory.Clients(ctx)
		_, _ = directory.Domains(ctx)
	}
	if repo.clientCalls != 1 || repo.domainCalls != 1 {
		t.Fatalf("calls clients %d domains %d, want 1 each", repo.clientCalls, repo.domainCalls)
	}

	directory.Forget()
	_, _ = directory.Clients(ctx)
	_, _ = directory.Domains(ctx)
	if repo.clientCalls != 2 || repo.domainCalls != 2 {
		t.Fatalf("after Forget calls clients %d domains %d, want 2 each", repo.clientCalls, repo.domainCalls)
	}
}

func TestDirectoryDoesNotCacheFailures(t *testing.T) {
	repo := &fakeDirectory{err: errors.New("offline")}
	directory := app.NewDirectoryService(repo)
	ctx := context.Background()

	_, _ = directory.Clients(ctx)
	repo.err, repo.clients = nil, []domain.Client{{Slug: "acme"}}
	clients, err := directory.Clients(ctx)
	if err != nil || len(clients) != 1 || repo.clientCalls != 2 {
		t.Fatalf("Clients = %v, %v after %d calls", clients, err, repo.clientCalls)
	}
}
