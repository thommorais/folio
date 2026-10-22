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
	calls           int
}

func (f *fakeProjects) List(_ context.Context, includeArchived bool) ([]domain.Project, error) {
	f.calls++
	f.includeArchived = includeArchived
	return f.projects, f.err
}

type fakeDirectory struct {
	clients     []domain.Client
	domains     []domain.Domain
	err         error
	clientCalls int
	domainCalls int
}

func (f *fakeDirectory) Clients(context.Context) ([]domain.Client, error) {
	f.clientCalls++
	return f.clients, f.err
}

func (f *fakeDirectory) Domains(context.Context) ([]domain.Domain, error) {
	f.domainCalls++
	return f.domains, f.err
}

type fakeContent struct {
	archived []bool
	limits   []int
	filters  []domain.EntryFilter
}

func (f *fakeContent) Issues(_ context.Context, _ string, limit int, archived bool) ([]domain.Issue, error) {
	f.limits = append(f.limits, limit)
	f.archived = append(f.archived, archived)
	return []domain.Issue{{Slug: "i"}}, nil
}

func (f *fakeContent) Entries(_ context.Context, _ string, filter domain.EntryFilter) ([]domain.Entry, error) {
	f.filters = append(f.filters, filter)
	return nil, nil
}

func (f *fakeContent) Plans(_ context.Context, _ string, limit int) ([]domain.Plan, error) {
	f.limits = append(f.limits, limit)
	return nil, nil
}
