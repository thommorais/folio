package folio_test

import (
	"net/http"
	"testing"
)

type notedIssue struct {
	ID     string `json:"id"`
	Note   string `json:"note"`
	NoteAt string `json:"note_at"`
}

func TestTicketNoteOverTheAPI(t *testing.T) {
	api, _, _ := newFeedbackAPI(t)

	res := api.do(api.owner, http.MethodPost, "/api/folio/projects/acme%2Fweb%2Fredesign/issues", `{"kind":"ticket","title":"Gate","note":"drafting the gate"}`)
	if res.Code != http.StatusCreated {
		t.Fatalf("create = %d %s", res.Code, res.Body)
	}
	var created notedIssue
	decodeInto(t, res, &created)
	if created.Note != "drafting the gate" || created.NoteAt == "" {
		t.Fatalf("created note = %q at %q", created.Note, created.NoteAt)
	}

	res = api.do(api.owner, http.MethodPatch, "/api/folio/issues/"+created.ID, `{"note":"waiting on review"}`)
	if res.Code != http.StatusOK {
		t.Fatalf("set note = %d %s", res.Code, res.Body)
	}
	var updated notedIssue
	decodeInto(t, res, &updated)
	if updated.Note != "waiting on review" || updated.NoteAt == "" {
		t.Fatalf("updated note = %q at %q", updated.Note, updated.NoteAt)
	}

	if res := api.do(api.owner, http.MethodPatch, "/api/folio/issues/"+created.ID, `{"note":"one\ntwo"}`); res.Code != http.StatusBadRequest {
		t.Errorf("two-line note = %d, want 400", res.Code)
	}

	res = api.do(api.owner, http.MethodPatch, "/api/folio/issues/"+created.ID, `{"note":""}`)
	if res.Code != http.StatusOK {
		t.Fatalf("clear note = %d %s", res.Code, res.Body)
	}
	var cleared notedIssue
	decodeInto(t, res, &cleared)
	if cleared.Note != "" || cleared.NoteAt != "" {
		t.Fatalf("cleared note = %q at %q", cleared.Note, cleared.NoteAt)
	}
}
