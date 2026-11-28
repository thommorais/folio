package ports

import (
	"context"

	"folio/desktop/internal/domain"
)

type RunFeed interface {
	Listen(ctx context.Context, apply func(domain.RunUpdate)) error
}
