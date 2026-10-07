package pb_test

import (
	"context"
	"errors"
	"slices"
	"strings"
	"testing"

	"folio/folio-core/adapters/pb"
	"folio/folio-core/domain"
)

func TestProjectSlugIsScopedToItsDomain(t *testing.T) {
	s := setup(t)
	repo := pb.NewProjectRepository(s.app)
	ctx := context.Background()

	other, err := repo.Create(ctx, domain.Project{
		ID: "pinfra000000001", DomainID: domain.DomainID(s.other.Id), Slug: "redesign", Name: "Redesign",
		Members: []domain.Member{{UserID: domain.UserID(s.owner.Id), Role: domain.RoleOwner}},
	})
	if err != nil {
		t.Fatalf("the same slug in another domain was refused: %v", err)
	}

	for in, want := range map[string]string{s.domain.Id: s.project.Id, s.other.Id: string(other.ID)} {
		got, err := repo.GetBySlug(ctx, domain.DomainID(in), "redesign")
		if err != nil {
			t.Fatalf("GetBySlug in %s: %v", in, err)
		}
		if string(got.ID) != want {
			t.Errorf("GetBySlug in %s = %s, want %s", in, got.ID, want)
		}
	}

	_, err = repo.Create(ctx, domain.Project{
		ID: "pinfra000000002", DomainID: domain.DomainID(s.other.Id), Slug: "redesign", Name: "Again",
		Members: []domain.Member{{UserID: domain.UserID(s.owner.Id), Role: domain.RoleOwner}},
	})
	if !errors.Is(err, domain.ErrConflict) {
		t.Fatalf("a duplicate slug in one domain = %v, want a conflict", err)
	}
}

func TestProjectSlugIndexIsScopedOnAnExistingDatabase(t *testing.T) {
	s := setup(t)

	c, err := s.app.FindCollectionByNameOrId(pb.ColProjects)
	if err != nil {
		t.Fatal(err)
	}
	c.RemoveIndex("idx_journ_projects_slug")
	c.AddIndex("idx_journ_projects_slug", true, "slug", "")
	if err := s.app.Save(c); err != nil {
		t.Fatal(err)
	}

	if err := pb.Register(s.app); err != nil {
		t.Fatal(err)
	}

	c, err = s.app.FindCollectionByNameOrId(pb.ColProjects)
	if err != nil {
		t.Fatal(err)
	}
	i := slices.IndexFunc(c.Indexes, func(idx string) bool { return strings.Contains(idx, "idx_journ_projects_slug") })
	if i < 0 {
		t.Fatal("the slug index is gone")
	}
	idx := strings.ReplaceAll(strings.ReplaceAll(c.Indexes[i], "`", ""), "\"", "")
	if !strings.Contains(idx, "UNIQUE") || !strings.Contains(idx, "(domain, slug)") {
		t.Errorf("index = %s, want unique on (domain, slug)", c.Indexes[i])
	}
}

func TestAProjectKnowsItsClientAndDomainSlugs(t *testing.T) {
	s := setup(t)

	got, err := pb.NewProjectRepository(s.app).GetByID(context.Background(), domain.ProjectID(s.project.Id))
	if err != nil {
		t.Fatal(err)
	}
	if got.ClientSlug != "acme" || got.DomainSlug != "web" {
		t.Errorf("client/domain = %s/%s, want acme/web", got.ClientSlug, got.DomainSlug)
	}
	if got.Ref() != "acme/web/redesign" {
		t.Errorf("Ref() = %q, want acme/web/redesign", got.Ref())
	}
}
