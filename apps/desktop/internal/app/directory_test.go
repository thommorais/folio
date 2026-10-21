package app_test

import (
	"context"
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
