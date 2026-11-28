package rules_test

import (
	"errors"
	"slices"
	"strings"
	"testing"

	"folio/folio-core/domain"
	"folio/folio-core/domain/rules"
)

func TestNormalizeHostKeepsOnlyTheHostname(t *testing.T) {
	for input, want := range map[string]string{
		"app.acme.test":                   "app.acme.test",
		"APP.Acme.TEST":                   "app.acme.test",
		"  app.acme.test  ":               "app.acme.test",
		"app.acme.test:8443":              "app.acme.test",
		"https://app.acme.test":           "app.acme.test",
		"http://localhost:3000/x?y=1#z":   "localhost",
		"app.acme.test.":                  "app.acme.test",
		"https://user:pw@app.acme.test/a": "app.acme.test",
		"[::1]:8080":                      "::1",
		"http://[2001:db8::1]/path":       "2001:db8::1",
		"":                                "",
	} {
		if got := rules.NormalizeHost(input); got != want {
			t.Errorf("NormalizeHost(%q) = %q, want %q", input, got, want)
		}
	}
}

func aThread() domain.FeedbackThread {
	return domain.FeedbackThread{
		WidgetID: "t1",
		Host:     "app.acme.test",
		Anchor:   domain.FeedbackAnchor{XPath: "/html/body/main", OffsetX: 0.5, OffsetY: 0.25, Page: "/settings"},
		Status:   domain.FeedbackOpen,
		Messages: []domain.FeedbackMessage{{WidgetID: "m1", Content: "The save button is hidden.", CreatedMs: 1}},
	}
}

func TestAValidThreadPasses(t *testing.T) {
	if err := rules.ValidateFeedbackThread(aThread()); err != nil {
		t.Fatal(err)
	}
}

func TestAnInvalidThreadNamesTheField(t *testing.T) {
	long := strings.Repeat("x", rules.FeedbackContentMaxLen+1)
	for field, change := range map[string]func(*domain.FeedbackThread){
		"widget_id":       func(th *domain.FeedbackThread) { th.WidgetID = "" },
		"host":            func(th *domain.FeedbackThread) { th.Host = "" },
		"anchor.xpath":    func(th *domain.FeedbackThread) { th.Anchor.XPath = " " },
		"anchor.page":     func(th *domain.FeedbackThread) { th.Anchor.Page = "" },
		"anchor.offset":   func(th *domain.FeedbackThread) { th.Anchor.OffsetX = 1.5 },
		"messages":        func(th *domain.FeedbackThread) { th.Messages = nil },
		"message.content": func(th *domain.FeedbackThread) { th.Messages[0].Content = long },
		"message.widget":  func(th *domain.FeedbackThread) { th.Messages[0].WidgetID = strings.Repeat("m", rules.WidgetIDMaxLen+1) },
	} {
		th := aThread()
		th.Messages = slices.Clone(th.Messages)
		change(&th)
		var invalid domain.ValidationError
		if err := rules.ValidateFeedbackThread(th); !errors.As(err, &invalid) || !strings.HasPrefix(invalid.Field, strings.Split(field, ".")[0]) {
			t.Errorf("%s: err %v", field, err)
		}
	}
}

func TestAMessageNeedsContentAndAWidgetID(t *testing.T) {
	if err := rules.ValidateFeedbackMessage(domain.FeedbackMessage{WidgetID: "m2", Content: "ok", CreatedMs: 1}); err != nil {
		t.Fatal(err)
	}
	for _, m := range []domain.FeedbackMessage{
		{WidgetID: "m2", Content: "  ", CreatedMs: 1},
		{Content: "ok", CreatedMs: 1},
		{WidgetID: "m2", Content: "ok"},
	} {
		if err := rules.ValidateFeedbackMessage(m); !errors.Is(err, domain.ErrValidation) {
			t.Errorf("%+v: err %v", m, err)
		}
	}
}

func TestResolvingAThreadSetsItsStatus(t *testing.T) {
	if got := rules.ResolveFeedback(true); got != domain.FeedbackResolved {
		t.Errorf("resolved: got %s", got)
	}
	if got := rules.ResolveFeedback(false); got != domain.FeedbackOpen {
		t.Errorf("reopened: got %s", got)
	}
}

func aDoc() domain.FeedbackDoc {
	return domain.FeedbackDoc{
		WidgetID:  "d1",
		Host:      "app.acme.test",
		Anchor:    domain.FeedbackAnchor{XPath: "/html/body/h1", OffsetX: 0, OffsetY: 1, Page: "/pricing"},
		Status:    domain.FeedbackOpen,
		Content:   "Pricing per seat",
		CreatedMs: 1,
	}
}

func TestADocNeedsContentAnAnchorAndAHost(t *testing.T) {
	if err := rules.ValidateFeedbackDoc(aDoc()); err != nil {
		t.Fatal(err)
	}
	for field, change := range map[string]func(*domain.FeedbackDoc){
		"widget_id":   func(d *domain.FeedbackDoc) { d.WidgetID = "" },
		"host":        func(d *domain.FeedbackDoc) { d.Host = "" },
		"anchor.page": func(d *domain.FeedbackDoc) { d.Anchor.Page = "" },
		"content":     func(d *domain.FeedbackDoc) { d.Content = "" },
		"created_ms":  func(d *domain.FeedbackDoc) { d.CreatedMs = 0 },
	} {
		d := aDoc()
		change(&d)
		var invalid domain.ValidationError
		if err := rules.ValidateFeedbackDoc(d); !errors.As(err, &invalid) || invalid.Field != field {
			t.Errorf("%s: err %v", field, err)
		}
	}
}

func TestACorrectionNeedsAKnownStatus(t *testing.T) {
	ok := domain.FeedbackCorrection{WidgetID: "c1", Content: "Say per user.", Status: domain.CorrectionPending, CreatedMs: 1}
	if err := rules.ValidateFeedbackCorrection(ok); err != nil {
		t.Fatal(err)
	}
	for _, c := range []domain.FeedbackCorrection{
		{WidgetID: "c1", Content: "x", Status: "rejected", CreatedMs: 1},
		{WidgetID: "c1", Content: "", Status: domain.CorrectionPending, CreatedMs: 1},
		{Content: "x", Status: domain.CorrectionPending, CreatedMs: 1},
	} {
		if err := rules.ValidateFeedbackCorrection(c); !errors.Is(err, domain.ErrValidation) {
			t.Errorf("%+v: err %v", c, err)
		}
	}
}

func TestValidateHostAcceptsHostnamesAndAddresses(t *testing.T) {
	for _, host := range []string{"app.acme.test", "localhost", "stg-1.acme.io", "127.0.0.1", "::1", "2001:db8::1"} {
		if err := rules.ValidateHost(host); err != nil {
			t.Errorf("%q: %v", host, err)
		}
	}
	for _, host := range []string{"", "-app.acme.test", "app..acme.test", "app_acme.test", "app.acme.test/path", strings.Repeat("a", 64) + ".test", "a b"} {
		if err := rules.ValidateHost(host); !errors.Is(err, domain.ErrValidation) {
			t.Errorf("%q: want invalid, got %v", host, err)
		}
	}
}

func TestAThreadTicketQuotesTheMessagesAndLinksThePage(t *testing.T) {
	th := aThread()
	th.Messages = append(th.Messages, domain.FeedbackMessage{WidgetID: "m2", Content: "Still hidden on mobile.\nSecond line.", CreatedMs: 2})

	title, body := rules.FeedbackThreadTicket(th)

	if title != "The save button is hidden." {
		t.Errorf("title %q", title)
	}
	for _, want := range []string{
		"[app.acme.test/settings](https://app.acme.test/settings)",
		"> The save button is hidden.",
		"> Still hidden on mobile.\n> Second line.",
		"`t1`",
	} {
		if !strings.Contains(body, want) {
			t.Errorf("body has no %q:\n%s", want, body)
		}
	}
}

func TestATicketTitleIsTheFirstLineCutTo80Characters(t *testing.T) {
	th := aThread()
	th.Messages[0].Content = strings.Repeat("é", 100) + "\nmore"

	title, _ := rules.FeedbackThreadTicket(th)

	if n := len([]rune(title)); n != 80 || !strings.HasSuffix(title, "…") {
		t.Errorf("title has %d runes: %q", n, title)
	}
}

func TestALocalPageLinksOverHTTP(t *testing.T) {
	th := aThread()
	th.Host = "localhost"

	_, body := rules.FeedbackThreadTicket(th)

	if !strings.Contains(body, "(http://localhost/settings)") {
		t.Errorf("body:\n%s", body)
	}
}

func TestADocTicketCarriesTheContentAndCorrections(t *testing.T) {
	d := aDoc()
	d.Corrections = []domain.FeedbackCorrection{{WidgetID: "c1", Content: "Pricing per user", Status: domain.CorrectionPending, CreatedMs: 2}}

	title, body := rules.FeedbackDocTicket(d)

	if title != "Pricing per seat" {
		t.Errorf("title %q", title)
	}
	for _, want := range []string{"(https://app.acme.test/pricing)", "> Pricing per seat", "- pending: Pricing per user", "`d1`"} {
		if !strings.Contains(body, want) {
			t.Errorf("body has no %q:\n%s", want, body)
		}
	}
}
