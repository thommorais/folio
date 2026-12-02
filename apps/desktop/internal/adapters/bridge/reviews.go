package bridge

import (
	"context"
	"time"

	"github.com/wailsapp/wails/v3/pkg/application"

	"folio/desktop/internal/domain"
)

const ReviewChanged = "reviews:changed"

func init() {
	application.RegisterEvent[Review](ReviewChanged)
}

type Review struct {
	ID     string    `json:"id"`
	Repo   string    `json:"repo"`
	Dir    string    `json:"dir"`
	Goal   string    `json:"goal"`
	Status string    `json:"status"`
	At     time.Time `json:"at"`
}

type reviewSource interface {
	Reviews() []domain.Review
	Watch(changed func(domain.Review))
}

type Reviews struct {
	reviews reviewSource
	emit    func(Review)
}

func NewReviews(reviews reviewSource, emit func(Review)) *Reviews {
	return &Reviews{reviews: reviews, emit: emit}
}

func (r *Reviews) ServiceStartup(context.Context, application.ServiceOptions) error {
	r.reviews.Watch(func(changed domain.Review) { r.emit(reviewView(changed)) })
	return nil
}

func (r *Reviews) List() []Review {
	reviews := r.reviews.Reviews()
	out := make([]Review, len(reviews))
	for i, review := range reviews {
		out[i] = reviewView(review)
	}
	return out
}

func reviewView(r domain.Review) Review {
	return Review{ID: r.ID, Repo: r.Repo, Dir: r.Dir, Goal: r.Goal, Status: r.Status, At: r.At}
}
