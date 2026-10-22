package remote_test

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"net/http"
	"net/http/httptest"
	"slices"
	"testing"
	"time"

	"folio/desktop/internal/adapters/remote"
	"folio/desktop/internal/domain"
)

type realtimeServer struct {
	t             *testing.T
	subscribed    chan []string
	recorded      chan []string
	authorization chan string
	events        []string
	rejectWith    int
	hold          bool
}

func (s *realtimeServer) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	if r.URL.Path != "/api/realtime" {
		s.t.Errorf("unexpected %s %s", r.Method, r.URL.Path)
		return
	}
	if r.Method == http.MethodPost {
		var body struct {
			ClientID      string   `json:"clientId"`
			Subscriptions []string `json:"subscriptions"`
		}
		_ = json.NewDecoder(r.Body).Decode(&body)
		if body.ClientID != "client-1" {
			s.t.Errorf("clientId %q", body.ClientID)
		}
		s.authorization <- r.Header.Get("Authorization")
		if s.rejectWith != 0 {
			w.WriteHeader(s.rejectWith)
			return
		}
		s.recorded <- body.Subscriptions
		s.subscribed <- body.Subscriptions
		w.WriteHeader(http.StatusNoContent)
		return
	}
	w.Header().Set("Content-Type", "text/event-stream")
	_, _ = fmt.Fprint(w, "id:client-1\nevent:PB_CONNECT\ndata:{\"clientId\":\"client-1\"}\n\n")
	w.(http.Flusher).Flush()
	select {
	case <-s.subscribed:
	case <-r.Context().Done():
		return
	case <-time.After(time.Second):
		return
	}
	for _, event := range s.events {
		_, _ = fmt.Fprint(w, event)
		w.(http.Flusher).Flush()
	}
	if s.hold {
		<-r.Context().Done()
	}
}

func newRealtimeServer(t *testing.T, events ...string) (*realtimeServer, *httptest.Server) {
	s := &realtimeServer{t: t, subscribed: make(chan []string, 1), recorded: make(chan []string, 1), authorization: make(chan string, 1), events: events}
	server := httptest.NewServer(s)
	t.Cleanup(server.Close)
	return s, server
}

func record(collection, action, id, project string) string {
	return fmt.Sprintf("id:x\nevent:%s/*\ndata:{\"action\":%q,\"record\":{\"id\":%q,\"project\":%q,\"collectionName\":%q}}\n\n", collection, action, id, project, collection)
}

func TestWatchSubscribesToTheCollectionsOfEachTopic(t *testing.T) {
	s, server := newRealtimeServer(t)
	client := remote.New(server.URL, func() string { return "tok" })

	ready := false
	err := client.Watch(context.Background(), []domain.Topic{domain.TopicIssues, domain.TopicKnowledge}, func() { ready = true }, func(domain.Change) {})

	if err == nil {
		t.Fatal("Watch returned nil after the stream ended")
	}
	if !ready {
		t.Fatal("ready was not called")
	}
	if got := <-s.authorization; got != "tok" {
		t.Fatalf("authorization %q", got)
	}
	want := []string{"journ_issues/*", "journ_issue_links/*", "journ_knowledge/*"}
	if subscriptions := <-s.recorded; !slices.Equal(subscriptions, want) {
		t.Fatalf("subscriptions %v, want %v", subscriptions, want)
	}
}

func TestWatchMapsRecordEventsToChanges(t *testing.T) {
	_, server := newRealtimeServer(t,
		record("journ_issues", "update", "i1", "p1"),
		record("journ_issue_links", "create", "l1", ""),
		record("journ_entries", "delete", "e1", "p2"),
		record("journ_unknown", "update", "u1", "p1"),
	)
	client := remote.New(server.URL, func() string { return "tok" })

	var changes []domain.Change
	_ = client.Watch(context.Background(), domain.Topics, func() {}, func(c domain.Change) { changes = append(changes, c) })

	want := []domain.Change{
		{Topic: domain.TopicIssues, ID: "i1", ProjectID: "p1"},
		{Topic: domain.TopicIssues, ID: "l1"},
		{Topic: domain.TopicEntries, ID: "e1", ProjectID: "p2"},
	}
	if !slices.Equal(changes, want) {
		t.Fatalf("changes %v, want %v", changes, want)
	}
}

func TestWatchMapsRejectedSubscriptionToUnauthenticated(t *testing.T) {
	s, server := newRealtimeServer(t)
	s.rejectWith = http.StatusForbidden
	client := remote.New(server.URL, func() string { return "tok" })

	ready := false
	err := client.Watch(context.Background(), domain.Topics, func() { ready = true }, func(domain.Change) {})
	if !errors.Is(err, domain.ErrUnauthenticated) || ready {
		t.Fatalf("Watch = %v, ready %v", err, ready)
	}
}

func TestWatchNeedsAToken(t *testing.T) {
	client := remote.New("http://127.0.0.1:1", func() string { return "" })
	err := client.Watch(context.Background(), domain.Topics, func() {}, func(domain.Change) {})
	if !errors.Is(err, domain.ErrUnauthenticated) {
		t.Fatalf("Watch = %v", err)
	}
}

func TestWatchStopsWhenCancelled(t *testing.T) {
	s, server := newRealtimeServer(t)
	s.hold = true
	client := remote.New(server.URL, func() string { return "tok" })
	ctx, cancel := context.WithCancel(context.Background())

	done := make(chan error, 1)
	go func() { done <- client.Watch(ctx, domain.Topics, cancel, func(domain.Change) {}) }()
	select {
	case err := <-done:
		if !errors.Is(err, context.Canceled) {
			t.Fatalf("Watch = %v", err)
		}
	case <-time.After(2 * time.Second):
		t.Fatal("Watch did not stop after cancel")
	}
}
