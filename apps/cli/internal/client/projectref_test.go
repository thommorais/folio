package client

import (
	"net/http"
	"net/http/httptest"
	"testing"
)

func TestAProjectRefTravelsAsOnePathSegment(t *testing.T) {
	var got string
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		got = r.URL.EscapedPath()
		_, _ = w.Write([]byte(`{"tickets":[]}`))
	}))
	defer server.Close()

	if _, err := New(server.URL, "tok").ListTickets("acme/web/api", TicketFilter{}); err != nil {
		t.Fatal(err)
	}
	if want := "/api/folio/projects/acme%2Fweb%2Fapi/issues"; got != want {
		t.Errorf("requested %q, want %q", got, want)
	}

	if _, err := New(server.URL, "tok").GetProject("acme/web/api"); err != nil {
		t.Fatal(err)
	}
	if want := "/api/folio/projects/acme%2Fweb%2Fapi"; got != want {
		t.Errorf("requested %q, want %q", got, want)
	}
}
