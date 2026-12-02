package bridge

import (
	"context"
	"testing"
	"time"

	"github.com/wailsapp/wails/v3/pkg/application"

	"folio/desktop/internal/domain"
)

type stubReviews struct {
	reviews []domain.Review
	changes []domain.Review
}

func (s stubReviews) Reviews() []domain.Review { return s.reviews }

func (s stubReviews) Watch(changed func(domain.Review)) {
	for _, r := range s.changes {
		changed(r)
	}
}

func TestReviewsListsTheWaitingReviewsForTheWebview(t *testing.T) {
	at := time.Date(2026, 12, 2, 10, 0, 0, 0, time.UTC)
	reviews := NewReviews(stubReviews{reviews: []domain.Review{{
		ID: "rv_a", Repo: "git@github.com:thom/folio.git", Dir: "/src/folio", Goal: "gate", Status: "awaiting_human", At: at,
	}}}, func(Review) {})

	got := reviews.List()

	want := Review{ID: "rv_a", Repo: "git@github.com:thom/folio.git", Dir: "/src/folio", Goal: "gate", Status: "awaiting_human", At: at}
	if len(got) != 1 || got[0] != want {
		t.Fatalf("list %+v", got)
	}
}

func TestReviewsEmitsEachChange(t *testing.T) {
	var emitted []string
	reviews := NewReviews(stubReviews{changes: []domain.Review{{ID: "rv_a", Status: "accepted_consensus"}}}, func(r Review) {
		emitted = append(emitted, r.ID+":"+r.Status)
	})

	if err := reviews.ServiceStartup(context.Background(), application.ServiceOptions{}); err != nil {
		t.Fatal(err)
	}

	if len(emitted) != 1 || emitted[0] != "rv_a:accepted_consensus" {
		t.Fatalf("emitted %v", emitted)
	}
}
