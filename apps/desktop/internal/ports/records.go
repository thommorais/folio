package ports

import (
	"context"

	"folio/desktop/internal/domain"
)

type RecordRepository interface {
	Shared(context.Context, string) (domain.Shared, error)
	Plan(context.Context, string) (domain.Plan, error)
	Entry(context.Context, string) (domain.Entry, error)
	EntryBySlug(context.Context, string, string) (domain.Entry, error)
	Knowledge(context.Context, string, int) ([]domain.Knowledge, error)
	Note(context.Context, string) (domain.Knowledge, error)
	Search(context.Context, string, int) ([]domain.SearchHit, error)
}

type RecordUseCase interface {
	Shared(context.Context, string) (domain.Shared, error)
	Plan(context.Context, string) (domain.Plan, error)
	Entry(context.Context, string) (domain.Entry, error)
	EntryBySlug(context.Context, string, string) (domain.Entry, error)
	Knowledge(context.Context, string) ([]domain.Knowledge, error)
	Note(context.Context, string) (domain.Knowledge, error)
	Search(context.Context, string) ([]domain.SearchHit, error)
	Forget()
}
