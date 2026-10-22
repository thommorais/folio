package ui

import (
	"context"
	"slices"
	"testing"

	"folio/desktop/internal/domain"
)

type stubRecords struct {
	plan    domain.Plan
	entry   domain.Entry
	forgets *int
}

func (s stubRecords) Forget() {
	if s.forgets != nil {
		*s.forgets++
	}
}

func (s stubRecords) Shared(context.Context, string) (domain.Shared, error) {
	return domain.Shared{}, nil
}
func (s stubRecords) Plan(context.Context, string) (domain.Plan, error)   { return s.plan, nil }
func (s stubRecords) Entry(context.Context, string) (domain.Entry, error) { return s.entry, nil }
func (s stubRecords) EntryBySlug(context.Context, string, string) (domain.Entry, error) {
	return s.entry, nil
}
func (s stubRecords) Knowledge(context.Context, string) ([]domain.Knowledge, error) { return nil, nil }
func (s stubRecords) Note(context.Context, string) (domain.Knowledge, error) {
	return domain.Knowledge{}, nil
}
func (s stubRecords) Search(context.Context, string) ([]domain.SearchHit, error) { return nil, nil }

func ids[T any](items []T, id func(T) string) []string {
	var out []string
	for _, item := range items {
		out = append(out, id(item))
	}
	return out
}

func issueID(i domain.Issue) string { return i.ID }
func entryID(e domain.Entry) string { return e.ID }

func TestLoadRecordsKeepsJournalKindOrder(t *testing.T) {
	content := &stubContent{
		live:  []domain.Issue{{ID: "i1"}},
		plans: []domain.Plan{{ID: "pl1"}},
		entries: map[domain.EntryKind][]domain.Entry{
			domain.EntryJournal: {{ID: "j1"}, {ID: "j2"}},
			domain.EntryDoc:     {{ID: "d1"}},
			domain.EntryLog:     {{ID: "l1"}},
		},
	}
	app := projectApp(t, content)
	journal := deskRoute
	journal.section = "journal"

	data, err := loadRecords(app, journal)
	if err != nil || !data.found {
		t.Fatalf("loadRecords = %v, %v", data.found, err)
	}
	if got := ids(data.entries, entryID); !slices.Equal(got, []string{"j1", "j2", "d1"}) {
		t.Fatalf("entries %v", got)
	}
	if len(data.issues) != 1 || len(data.plans) != 1 {
		t.Fatalf("issues %v plans %v", data.issues, data.plans)
	}
}

func TestLoadRecordDetailJoinsActiveThenArchivedIssues(t *testing.T) {
	content := &stubContent{
		live:     []domain.Issue{{ID: "i1"}},
		archived: []domain.Issue{{ID: "i2"}},
		entries:  map[domain.EntryKind][]domain.Entry{domain.EntryLog: {{ID: "l1"}}},
	}
	app := projectApp(t, content)
	app.deps.Records = stubRecords{plan: domain.Plan{ID: "pl1", ProjectID: "p1"}}
	plan := deskRoute
	plan.section, plan.plan = "plans", "pl1"

	data, err := loadRecordDetail(app, plan)
	if err != nil {
		t.Fatalf("loadRecordDetail = %v", err)
	}
	if got := ids(data.data.issues, issueID); !slices.Equal(got, []string{"i1", "i2"}) {
		t.Fatalf("issues %v", got)
	}
	if got := ids(data.logs, entryID); !slices.Equal(got, []string{"l1"}) {
		t.Fatalf("logs %v", got)
	}
}
