package pb_test

import (
	"context"
	"errors"
	"slices"
	"strings"
	"testing"

	"ganigeorgiev.com/pocketbase/pocketbase/core"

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

func TestProjectNamesAreUniquePerDomainIgnoringCase(t *testing.T) {
	s := setup(t)

	c, err := s.app.FindCollectionByNameOrId(pb.ColProjects)
	if err != nil {
		t.Fatal(err)
	}
	dup := core.NewRecord(c)
	dup.Set("slug", "another")
	dup.Set("name", "  REDESIGN ")
	dup.Set("domain", s.domain.Id)
	if err := s.app.Save(dup); err == nil {
		t.Fatal("a second project with the same name in a domain was accepted")
	}

	elsewhere := core.NewRecord(c)
	elsewhere.Set("slug", "redesign")
	elsewhere.Set("name", "Redesign")
	elsewhere.Set("domain", s.other.Id)
	if err := s.app.Save(elsewhere); err != nil {
		t.Fatalf("the same name in another domain was refused: %v", err)
	}
}

func TestNamesInListsADomainsNamesExceptOne(t *testing.T) {
	s := setup(t)
	repo := pb.NewProjectRepository(s.app)

	names, err := repo.NamesIn(context.Background(), domain.DomainID(s.domain.Id), "")
	if err != nil || len(names) != 1 || names[0] != "Redesign" {
		t.Fatalf("names = %v (%v), want [Redesign]", names, err)
	}
	names, err = repo.NamesIn(context.Background(), domain.DomainID(s.domain.Id), domain.ProjectID(s.project.Id))
	if err != nil || len(names) != 0 {
		t.Fatalf("names = %v (%v), want none once the project itself is excluded", names, err)
	}
}

func TestExistingDuplicateNamesAreNumberedBeforeTheIndexIsBuilt(t *testing.T) {
	s := setup(t)

	c, err := s.app.FindCollectionByNameOrId(pb.ColProjects)
	if err != nil {
		t.Fatal(err)
	}
	c.RemoveIndex("idx_journ_projects_name")
	if err := s.app.Save(c); err != nil {
		t.Fatal(err)
	}
	for _, slug := range []string{"copy-a", "copy-b"} {
		newRecord(t, s.app, pb.ColProjects, map[string]any{"slug": slug, "name": "redesign", "domain": s.domain.Id})
	}

	if err := pb.Register(s.app); err != nil {
		t.Fatalf("Register refused a database with duplicate names: %v", err)
	}

	names, err := pb.NewProjectRepository(s.app).NamesIn(context.Background(), domain.DomainID(s.domain.Id), "")
	if err != nil {
		t.Fatal(err)
	}
	slices.Sort(names)
	if want := []string{"Redesign", "redesign #2", "redesign #3"}; !slices.Equal(names, want) {
		t.Errorf("names = %v, want %v", names, want)
	}
}
