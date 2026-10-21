package app_test

import (
	"context"
	"testing"

	"folio/desktop/internal/app"
	"folio/desktop/internal/domain"
)

func TestListProjectsDelegatesToRepository(t *testing.T) {
	repo := &fakeProjects{projects: []domain.Project{{Slug: "a"}, {Slug: "b"}}}
	projects := app.NewProjectService(repo)

	got, err := projects.List(context.Background(), true)
	if err != nil {
		t.Fatalf("List: %v", err)
	}
	if len(got) != 2 || !repo.includeArchived {
		t.Fatalf("got %d projects, includeArchived = %v", len(got), repo.includeArchived)
	}
}

func TestInDomainKeepsArchivedAndFiltersByDomain(t *testing.T) {
	repo := &fakeProjects{projects: []domain.Project{
		{Slug: "a", DomainID: "d1"},
		{Slug: "b", DomainID: "d2"},
		{Slug: "c", DomainID: "d1", Archived: true},
	}}
	projects := app.NewProjectService(repo)

	got, err := projects.InDomain(context.Background(), "d1")
	if err != nil {
		t.Fatalf("InDomain: %v", err)
	}
	if !repo.includeArchived {
		t.Fatal("archived projects not requested")
	}
	if len(got) != 2 || got[0].Slug != "a" || got[1].Slug != "c" {
		t.Fatalf("got %+v", got)
	}
}

func TestInDomainPropagatesErrors(t *testing.T) {
	repo := &fakeProjects{err: domain.ErrUnauthenticated}
	if _, err := app.NewProjectService(repo).InDomain(context.Background(), "d1"); err != domain.ErrUnauthenticated {
		t.Fatalf("err = %v", err)
	}
}
