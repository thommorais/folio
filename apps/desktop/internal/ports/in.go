package ports

import (
	"context"

	"folio/desktop/internal/domain"
)

type RunsUseCase interface {
	Watch(ctx context.Context, changed func(domain.VerifyRun)) error
	Runs() []domain.VerifyRun
	Run(id string) (domain.VerifyRun, bool)
}

type ReviewsUseCase interface {
	Apply(review domain.Review)
	Watch(changed func(domain.Review))
	Reviews() []domain.Review
}
