package app

import (
	"testing"
	"time"

	"folio/desktop/internal/domain"
)

func pending(id, status string, at time.Time) domain.Review {
	return domain.Review{ID: id, Repo: "git@github.com:thom/folio.git", Dir: "/src/folio", Goal: "goal " + id, Status: status, At: at}
}

func ids(reviews []domain.Review) []string {
	var out []string
	for _, r := range reviews {
		out = append(out, r.ID)
	}
	return out
}

func TestReviewsServiceKeepsTheReviewsThatWaitOnTheHuman(t *testing.T) {
	at := time.Date(2026, 12, 2, 10, 0, 0, 0, time.UTC)
	reviews := NewReviewsService()

	reviews.Apply(pending("rv_a", "awaiting_human", at))
	reviews.Apply(pending("rv_b", "needs_human", at.Add(time.Minute)))
	reviews.Apply(pending("rv_c", "in_review", at.Add(2*time.Minute)))

	if got := ids(reviews.Reviews()); len(got) != 2 || got[0] != "rv_b" || got[1] != "rv_a" {
		t.Fatalf("reviews %v", got)
	}
}

func TestReviewsServiceDropsADecidedReviewAndNotifies(t *testing.T) {
	at := time.Date(2026, 12, 2, 10, 0, 0, 0, time.UTC)
	reviews := NewReviewsService()
	var changed []string
	reviews.Watch(func(r domain.Review) { changed = append(changed, r.ID+":"+r.Status) })

	reviews.Apply(pending("rv_a", "awaiting_human", at))
	reviews.Apply(pending("rv_a", "accepted_consensus", at.Add(time.Minute)))

	if got := reviews.Reviews(); len(got) != 0 {
		t.Fatalf("reviews %v", ids(got))
	}
	if len(changed) != 2 || changed[0] != "rv_a:awaiting_human" || changed[1] != "rv_a:accepted_consensus" {
		t.Fatalf("changed %v", changed)
	}
}

func TestReviewsServiceIgnoresAReviewItNeverHeldThatDoesNotWait(t *testing.T) {
	reviews := NewReviewsService()
	var changed int
	reviews.Watch(func(domain.Review) { changed++ })

	reviews.Apply(pending("rv_a", "in_review", time.Now()))

	if changed != 0 {
		t.Fatalf("notified %d times", changed)
	}
}
