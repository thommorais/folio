package pb_test

import (
	"context"
	"testing"

	"ganigeorgiev.com/pocketbase/dbx"

	"folio/folio-core/adapters/pb"
	"folio/folio-core/domain"
)

func projectNames(t *testing.T, s scenario, in string) []string {
	t.Helper()

	names, err := pb.NewProjectRepository(s.app).NamesIn(context.Background(), domain.DomainID(in), "")
	if err != nil {
		t.Fatal(err)
	}
	return names
}

func TestDomainRepositoryCreatesADomain(t *testing.T) {
	s := setup(t)
	repo := pb.NewDomainRepository(s.app)

	got, err := repo.Create(context.Background(), domain.Domain{
		ID: "ddata0000000001", ClientID: domain.ClientID(s.client.Id), Slug: "data", Name: "Data", Descr: "pipelines",
	})
	if err != nil {
		t.Fatal(err)
	}
	if got.Slug != "data" || got.ClientSlug != "acme" || got.Descr != "pipelines" {
		t.Errorf("created = %+v", got)
	}

	_, err = repo.Create(context.Background(), domain.Domain{
		ID: "ddata0000000002", ClientID: domain.ClientID(s.client.Id), Slug: "data", Name: "Again",
	})
	if err == nil {
		t.Fatal("a second domain with the same slug under one client was accepted")
	}
}

func TestEmptyDomainsGetADefaultProjectOnce(t *testing.T) {
	s := setup(t)
	empty := newRecord(t, s.app, pb.ColDomains, map[string]any{"client": s.client.Id, "slug": "empty", "name": "Empty"})
	if _, err := s.app.DB().Delete("_params", dbx.HashExp{"id": pb.DefaultProjectsParam}).Execute(); err != nil {
		t.Fatal(err)
	}

	if err := pb.Register(s.app); err != nil {
		t.Fatal(err)
	}

	if got := projectNames(t, s, empty.Id); len(got) != 1 || got[0] != "default" {
		t.Fatalf("empty domain projects = %v, want [default]", got)
	}
	if got := projectNames(t, s, s.domain.Id); len(got) != 1 || got[0] != "Redesign" {
		t.Errorf("a domain that already had a project got %v", got)
	}

	if _, err := s.app.DB().Delete(pb.ColProjects, dbx.HashExp{"domain": empty.Id}).Execute(); err != nil {
		t.Fatal(err)
	}
	if err := pb.Register(s.app); err != nil {
		t.Fatal(err)
	}
	if got := projectNames(t, s, empty.Id); len(got) != 0 {
		t.Errorf("the default came back after it was deleted: %v", got)
	}
}
