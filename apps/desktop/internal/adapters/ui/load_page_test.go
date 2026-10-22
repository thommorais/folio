package ui

import (
	"errors"
	"strings"
	"testing"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/widget"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

func TestLoadPageRendersData(t *testing.T) {
	app, _ := newTestApp(t, stubDirectory{}, nil)
	body := kit.Column(0)
	var got string

	loadPage(app, body, route{}, func() (string, error) { return "data", nil }, func(s string) { got = s }, nil)
	if got != "data" {
		t.Fatalf("rendered %q", got)
	}
}

func TestLoadPageShowsFailureWithRetry(t *testing.T) {
	app, _ := newTestApp(t, stubDirectory{}, nil)
	body := kit.Column(0)

	loadPage(app, body, route{}, func() (string, error) { return "", errors.New("offline") }, func(string) { t.Fatal("rendered after an error") }, nil)
	if !strings.Contains(strings.Join(strs(body), " "), "offline") {
		t.Fatalf("no load error in %v", strs(body))
	}
}

func TestLoadPageShowsNotFound(t *testing.T) {
	app, _ := newTestApp(t, stubDirectory{}, nil)
	body := kit.Column(0)
	missing := widget.NewLabel("missing")

	loadPage(app, body, route{}, func() (string, error) { return "", domain.ErrNotFound }, func(string) { t.Fatal("rendered a missing record") }, func() fyne.CanvasObject { return missing })
	if len(body.Objects) != 1 || body.Objects[0] != missing {
		t.Fatalf("body %v", body.Objects)
	}
}

func TestLoadPageIgnoresResultsForAPageTheUserLeft(t *testing.T) {
	app, _ := newTestApp(t, stubDirectory{}, nil)
	var pending []func()
	app.spawn = func(f func()) { pending = append(pending, f) }
	body := kit.Column(0)

	loadPage(app, body, route{}, func() (string, error) { return "", errors.New("late") }, func(string) { t.Fatal("rendered a stale page") }, nil)
	app.visit++
	for _, run := range pending {
		run()
	}
	if len(body.Objects) != 0 {
		t.Fatalf("stale result changed the body: %v", body.Objects)
	}
}
