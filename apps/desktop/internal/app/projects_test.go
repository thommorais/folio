package app_test

import (
	"context"
	"errors"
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

func TestProjectsCacheEachArchivedFlagUntilForgotten(t *testing.T) {
	repo := &fakeProjects{projects: []domain.Project{{Slug: "a", DomainID: "d1"}}}
	projects := app.NewProjectService(repo)
	ctx := context.Background()

	_, _ = projects.List(ctx, true)
	_, _ = projects.InDomain(ctx, "d1")
	_, _ = projects.List(ctx, false)
	_, _ = projects.List(ctx, false)
	if repo.calls != 2 {
		t.Fatalf("calls %d, want 2", repo.calls)
	}

	projects.Forget()
	_, _ = projects.List(ctx, true)
	if repo.calls != 3 {
		t.Fatalf("after Forget calls %d, want 3", repo.calls)
	}
}

func TestProjectsDoNotCacheFailures(t *testing.T) {
	repo := &fakeProjects{err: errors.New("offline")}
	projects := app.NewProjectService(repo)
	ctx := context.Background()

	_, _ = projects.List(ctx, true)
	repo.err = nil
	_, _ = projects.List(ctx, true)
	if repo.calls != 2 {
		t.Fatalf("calls %d, want 2", repo.calls)
	}
}
