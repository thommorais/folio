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
