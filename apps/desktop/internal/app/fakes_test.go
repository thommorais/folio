package app_test

import (
	"context"

	"folio/desktop/internal/domain"
)

type fakeGateway struct {
	session  domain.Session
	err      error
	identity string
	password string
}

func (f *fakeGateway) Login(_ context.Context, identity, password string) (domain.Session, error) {
	f.identity, f.password = identity, password
	return f.session, f.err
}

type fakeStore struct {
	session domain.Session
	loadErr error
	cleared bool
}

func (f *fakeStore) Load() (domain.Session, error) { return f.session, f.loadErr }

func (f *fakeStore) Save(session domain.Session) error {
	f.session = session
	return nil
}

func (f *fakeStore) Clear() error {
	f.session = domain.Session{}
	f.cleared = true
	return nil
}

type fakeProjects struct {
	projects        []domain.Project
	err             error
	includeArchived bool
}

func (f *fakeProjects) List(_ context.Context, includeArchived bool) ([]domain.Project, error) {
	f.includeArchived = includeArchived
	return f.projects, f.err
}

type fakeDirectory struct {
	clients []domain.Client
	domains []domain.Domain
	err     error
}

func (f *fakeDirectory) Clients(context.Context) ([]domain.Client, error) { return f.clients, f.err }
func (f *fakeDirectory) Domains(context.Context) ([]domain.Domain, error) { return f.domains, f.err }
