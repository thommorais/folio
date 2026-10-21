package app_test

import (
	"context"
	"reflect"
	"testing"

	"folio/desktop/internal/app"
	"folio/desktop/internal/domain"
)

func TestContentAsksForWholeLists(t *testing.T) {
	repo := &fakeContent{}
	content := app.NewContentService(repo)
	ctx := context.Background()

	if _, err := content.Issues(ctx, "p", true); err != nil {
		t.Fatal(err)
	}
	if _, err := content.Plans(ctx, "p"); err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(repo.archived, []bool{true}) {
		t.Fatalf("archived = %v", repo.archived)
	}
	if !reflect.DeepEqual(repo.limits, []int{domain.MaxPageSize, domain.MaxPageSize}) {
		t.Fatalf("limits = %v", repo.limits)
	}
}

func TestContentEntriesDefaultsToWholeList(t *testing.T) {
	repo := &fakeContent{}
	content := app.NewContentService(repo)
	ctx := context.Background()

	_, _ = content.Entries(ctx, "p", domain.EntryFilter{Kind: domain.EntryLog})
	_, _ = content.Entries(ctx, "p", domain.EntryFilter{Kind: domain.EntryLog, Limit: 1})
	want := []domain.EntryFilter{
		{Kind: domain.EntryLog, Limit: domain.MaxPageSize},
		{Kind: domain.EntryLog, Limit: 1},
	}
	if !reflect.DeepEqual(repo.filters, want) {
		t.Fatalf("filters = %+v", repo.filters)
	}
}
