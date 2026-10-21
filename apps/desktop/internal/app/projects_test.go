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
