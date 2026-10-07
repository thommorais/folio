package services_test

import (
	"context"
	"errors"
	"testing"

	"folio/folio-core/domain"
	"folio/folio-core/ports"
	"folio/folio-core/services"
)

type createDomainFixture struct {
	svc      *services.DomainService
	domains  *fakeDomains
	projects *fakeProjects
}

func newCreateDomainFixture() *createDomainFixture {
	clients := newFakeClients()
	clients.items["c-acme"] = domain.Client{ID: "c-acme", Slug: "acme", Name: "Acme", Owners: []domain.UserID{"u-boss"}}
	clients.visible["u-dev"] = []domain.ClientID{"c-acme"}

	domains := newFakeDomains()
	domains.items["d-web"] = domain.Domain{
		ID: "d-web", ClientID: "c-acme", ClientSlug: "acme", Slug: "web", Name: "Web",
		ClientOwners: []domain.UserID{"u-boss"},
	}

	projects := newFakeProjects()
	clock := &fakeClock{now: testNow}
	ids := &seqIDs{prefix: "gen"}
	projectSvc := services.NewProjectService(projects, domains, clients, services.NewProjectGuard(projects), clock, ids, nopLogger{})

	return &createDomainFixture{
		svc:      services.NewDomainService(domains, clients, projectSvc, ids, clock),
		domains:  domains,
		projects: projects,
	}
}

func (f *createDomainFixture) defaults(in domain.DomainID) []domain.Project {
	var out []domain.Project
	for _, p := range f.projects.items {
		if p.DomainID == in {
			out = append(out, p)
		}
	}
	return out
}

func TestCreateDomainStartsWithADefaultProject(t *testing.T) {
	f := newCreateDomainFixture()

	got, err := f.svc.CreateDomain(context.Background(), ports.Actor{UserID: "u-boss"}, "acme", ports.CreateDomainInput{Name: "Data Platform"})
	if err != nil {
		t.Fatal(err)
	}
	if got.Slug != "data-platform" || got.ClientID != "c-acme" {
		t.Errorf("domain = %+v, want slug data-platform under c-acme", got)
	}

	projects := f.defaults(got.ID)
	if len(projects) != 1 || projects[0].Name != "default" || projects[0].Slug != "default" {
		t.Fatalf("projects = %+v, want one named default", projects)
	}
	if role, ok := projects[0].RoleOf("u-boss"); !ok || role != domain.RoleOwner {
		t.Errorf("the creator is %q (member %v) on the default project, want owner", role, ok)
	}
}

func TestCreateDomainIsForClientOwners(t *testing.T) {
	in := ports.CreateDomainInput{Name: "Ops"}

	for _, tc := range []struct {
		name  string
		actor ports.Actor
		want  error
	}{
		{"client owner", ports.Actor{UserID: "u-boss"}, nil},
		{"superuser", ports.Actor{UserID: "u-root", Superuser: true}, nil},
		{"a visible non-owner", ports.Actor{UserID: "u-dev"}, domain.ErrForbidden},
		{"a stranger", ports.Actor{UserID: "u-stranger"}, domain.ErrNotFound},
	} {
		t.Run(tc.name, func(t *testing.T) {
			f := newCreateDomainFixture()
			_, err := f.svc.CreateDomain(context.Background(), tc.actor, "acme", in)
			if tc.want == nil && err != nil {
				t.Fatalf("err = %v, want success", err)
			}
			if tc.want != nil && !errors.Is(err, tc.want) {
				t.Fatalf("err = %v, want %v", err, tc.want)
			}
			if tc.want != nil && len(f.domains.items) != 1 {
				t.Errorf("a refused create left %d domains behind", len(f.domains.items))
			}
		})
	}
}

func TestCreateDomainRefusesATakenSlugAndABadOne(t *testing.T) {
	f := newCreateDomainFixture()
	boss := ports.Actor{UserID: "u-boss"}

	if _, err := f.svc.CreateDomain(context.Background(), boss, "acme", ports.CreateDomainInput{Name: "Web"}); !errors.Is(err, domain.ErrConflict) {
		t.Errorf("a taken slug = %v, want a conflict", err)
	}
	if _, err := f.svc.CreateDomain(context.Background(), boss, "acme", ports.CreateDomainInput{Name: "Ok", Slug: "Not A Slug"}); !errors.Is(err, domain.ErrValidation) {
		t.Errorf("a bad slug = %v, want a validation error", err)
	}
}
