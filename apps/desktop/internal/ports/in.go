package ports

import (
	"context"

	"folio/desktop/internal/domain"
)

type AuthUseCase interface {
	Restore(ctx context.Context) (domain.Session, error)
	SignIn(ctx context.Context, identity, password string) (domain.Session, error)
	SignOut(ctx context.Context) error
}

type ProjectUseCase interface {
	List(ctx context.Context, includeArchived bool) ([]domain.Project, error)
	InDomain(ctx context.Context, domainID string) ([]domain.Project, error)
	Forget()
}

type DirectoryUseCase interface {
	Clients(ctx context.Context) ([]domain.Client, error)
	Domains(ctx context.Context) ([]domain.Domain, error)
	Forget()
}

type ContentUseCase interface {
	Issues(ctx context.Context, projectID string, archived bool) ([]domain.Issue, error)
	Entries(ctx context.Context, projectID string, filter domain.EntryFilter) ([]domain.Entry, error)
	Plans(ctx context.Context, projectID string) ([]domain.Plan, error)
	Forget()
}

type LiveUseCase interface {
	Watch(ctx context.Context, changed func(domain.Change))
}

type RunsUseCase interface {
	Watch(ctx context.Context, changed func(domain.VerifyRun)) error
	Runs() []domain.VerifyRun
	Run(id string) (domain.VerifyRun, bool)
}
