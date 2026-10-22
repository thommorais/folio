package ports

import (
	"context"

	"folio/desktop/internal/domain"
)

type AuthGateway interface {
	Login(ctx context.Context, identity, password string) (domain.Session, error)
}

type SessionStore interface {
	Load() (domain.Session, error)
	Save(session domain.Session) error
	Clear() error
}

type ProjectRepository interface {
	List(ctx context.Context, includeArchived bool) ([]domain.Project, error)
}

type DirectoryRepository interface {
	Clients(ctx context.Context) ([]domain.Client, error)
	Domains(ctx context.Context) ([]domain.Domain, error)
}

type ContentRepository interface {
	Issues(ctx context.Context, projectID string, limit int, archived bool) ([]domain.Issue, error)
	Entries(ctx context.Context, projectID string, filter domain.EntryFilter) ([]domain.Entry, error)
	Plans(ctx context.Context, projectID string, limit int) ([]domain.Plan, error)
}

type ChangeFeed interface {
	Watch(ctx context.Context, topics []domain.Topic, ready func(), changed func(domain.Change)) error
}

type RunFeed interface {
	Listen(ctx context.Context, apply func(domain.RunUpdate)) error
}
