package main

import (
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"strings"
	"testing"
)

func TestUseSelectsTheFullClientDomainSlugRef(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {
		_, _ = w.Write([]byte(`{"id":"p1","ref":"acme/web/api","slug":"api","name":"API","members":[]}`))
	}))
	defer server.Close()
	t.Setenv("FOLIO_URL", server.URL)
	t.Setenv("FOLIO_TOKEN", "tok")

	read, write, err := os.Pipe()
	if err != nil {
		t.Fatal(err)
	}
	stdout := os.Stdout
	os.Stdout = write
	t.Cleanup(func() { os.Stdout = stdout })

	cmd := useCommand()
	cmd.SetArgs([]string{"acme/web/api"})
	cmd.SetOut(io.Discard)
	cmd.SetErr(io.Discard)
	runErr := cmd.Execute()
	_ = write.Close()
	out, _ := io.ReadAll(read)

	if runErr != nil {
		t.Fatal(runErr)
	}
	if want := "export FOLIO_PROJECT=acme/web/api"; !strings.Contains(string(out), want) {
		t.Errorf("use printed %q, want %q", out, want)
	}
}
