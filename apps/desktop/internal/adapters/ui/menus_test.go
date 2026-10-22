package ui

import (
	"slices"
	"testing"

	"fyne.io/fyne/v2/test"
	"fyne.io/fyne/v2/widget"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

func menuItem(t *testing.T, menu *kit.Menu, text string) *kit.MenuItem {
	t.Helper()
	for _, o := range menu.Items() {
		if item, ok := find(o, func(m *kit.MenuItem) bool { return m.Text == text }); ok {
			return item
		}
	}
	t.Fatalf("menu has no %q", text)
	return nil
}

func ticketsMenuView(t *testing.T) *ticketsView {
	app := projectApp(t, &stubContent{})
	v := &ticketsView{app: app, route: ticketsRoute(), state: app.ticketsState(ticketsRoute().key()), list: kit.Column(0)}
	v.filterBar()
	return v
}

func TestTicketFilterSubmenusChangeTheFilterAndGoBack(t *testing.T) {
	v := ticketsMenuView(t)
	v.openFilterMenu(widget.NewLabel("anchor"))
	defer v.menu.Hide()

	test.Tap(menuItem(t, v.menu, "Status"))
	test.Tap(menuItem(t, v.menu, "Done"))
	if !slices.Contains(v.state.filter.EffectiveStatuses(), domain.StatusDone) {
		t.Fatalf("statuses %v", v.state.filter.EffectiveStatuses())
	}
	if !menuItem(t, v.menu, "Done").Checked {
		t.Fatal("submenu did not redraw the new selection")
	}

	test.Tap(menuItem(t, v.menu, "‹ Status"))
	test.Tap(menuItem(t, v.menu, "Priority"))
	test.Tap(menuItem(t, v.menu, "high"))
	if v.state.filter.Priority != domain.PriorityHigh {
		t.Fatalf("priority %q", v.state.filter.Priority)
	}
	test.Tap(menuItem(t, v.menu, "high"))
	if v.state.filter.Priority != "" {
		t.Fatalf("priority %q, want cleared", v.state.filter.Priority)
	}

	test.Tap(menuItem(t, v.menu, "‹ Priority"))
	test.Tap(menuItem(t, v.menu, "Tags"))
	test.Tap(menuItem(t, v.menu, kindTags[0]))
	if !slices.Equal(v.state.filter.Tags, []string{kindTags[0]}) {
		t.Fatalf("tags %v", v.state.filter.Tags)
	}
}

func TestTicketSortPicksAndResets(t *testing.T) {
	v := ticketsMenuView(t)
	v.openSortMenu(widget.NewLabel("anchor"))
	defer v.menu.Hide()

	test.Tap(menuItem(t, v.menu, sortLabels["title"]))
	if v.state.filter.Sort == nil || v.state.filter.Sort.Field != "title" {
		t.Fatalf("sort %+v", v.state.filter.Sort)
	}
	test.Tap(menuItem(t, v.menu, "Reset to status, priority"))
	if v.state.filter.Sort != nil {
		t.Fatalf("sort %+v, want reset", v.state.filter.Sort)
	}
}

func recordsMenuView(t *testing.T, section string) *recordsView {
	app := projectApp(t, &stubContent{})
	r := deskRoute
	r.section = section
	v := &recordsView{a: app, r: r, filter: &domain.ContentFilter{}, list: kit.Column(0), bar: kit.Column(0),
		data: recordsData{
			issues: []domain.Issue{{ID: "i1", Title: "First ticket"}},
			plans:  []domain.Plan{{ID: "pl1", Title: "First plan"}},
		}}
	v.menu = kit.ShowMenu(app.window.Canvas(), widget.NewLabel("anchor"), 240, v.filterItems()...)
	t.Cleanup(v.menu.Hide)
	return v
}

func TestRecordLogFiltersPickTicketOrPlan(t *testing.T) {
	v := recordsMenuView(t, "logs")
	v.filter.PlanID = "pl1"

	test.Tap(menuItem(t, v.menu, "Ticket"))
	test.Tap(menuItem(t, v.menu, "First ticket"))
	if v.filter.TicketID != "i1" || v.filter.PlanID != "" {
		t.Fatalf("ticket %q plan %q", v.filter.TicketID, v.filter.PlanID)
	}
	test.Tap(menuItem(t, v.menu, "First ticket"))
	if v.filter.TicketID != "" {
		t.Fatalf("ticket %q, want cleared", v.filter.TicketID)
	}

	test.Tap(menuItem(t, v.menu, "‹ Ticket"))
	test.Tap(menuItem(t, v.menu, "Plan"))
	v.filter.TicketID = "i1"
	test.Tap(menuItem(t, v.menu, "First plan"))
	if v.filter.PlanID != "pl1" || v.filter.TicketID != "" {
		t.Fatalf("plan %q ticket %q", v.filter.PlanID, v.filter.TicketID)
	}
}

func TestRecordPlanAndJournalFilters(t *testing.T) {
	plans := recordsMenuView(t, "plans")
	test.Tap(menuItem(t, plans.menu, "Status"))
	test.Tap(menuItem(t, plans.menu, "Done"))
	if !slices.Contains(plans.filter.Statuses, "done") || !slices.Contains(plans.filter.Statuses, "draft") {
		t.Fatalf("statuses %v", plans.filter.Statuses)
	}

	journal := recordsMenuView(t, "journal")
	test.Tap(menuItem(t, journal.menu, "Type"))
	test.Tap(menuItem(t, journal.menu, entryKindLabel(domain.EntryDoc)))
	if !slices.Equal(journal.filter.Kinds, []domain.EntryKind{domain.EntryDoc}) {
		t.Fatalf("kinds %v", journal.filter.Kinds)
	}
}

func TestRecordSortPicksAndResets(t *testing.T) {
	v := recordsMenuView(t, "logs")
	v.menu.SetItems(v.sortItems()...)

	test.Tap(menuItem(t, v.menu, "Updated"))
	if v.filter.Sort == nil || v.filter.Sort.Field != "updated" {
		t.Fatalf("sort %+v", v.filter.Sort)
	}
	test.Tap(menuItem(t, v.menu, "Reset to newest"))
	if v.filter.Sort != nil {
		t.Fatalf("sort %+v, want reset", v.filter.Sort)
	}
}
