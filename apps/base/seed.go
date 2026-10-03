package main

import (
	"context"
	"database/sql"
	"errors"
	"fmt"

	"github.com/pocketbase/pocketbase"
	"github.com/pocketbase/pocketbase/core"
	"github.com/spf13/cobra"

	folio "folio/folio-core"
	"folio/folio-core/domain"
	"folio/folio-core/ports"
	"folio/folio-core/services"
)

const (
	seedEmail    = "user@test.com"
	seedPassword = "pass@test"

	editorEmail = "editor@test.com"
	viewerEmail = "viewer@test.com"
)

func newSeedCommand(app *pocketbase.PocketBase) *cobra.Command {
	var force bool

	cmd := &cobra.Command{
		Use:   "seed",
		Short: "Create the demo user and fill the workspace with example data",
		RunE: func(_ *cobra.Command, _ []string) error {
			if err := app.Bootstrap(); err != nil {
				return err
			}
			if err := folio.Migrate(app); err != nil {
				return fmt.Errorf("migrate: %w", err)
			}

			// Refuse to add demo data to a database that is already in use.
			if !force {
				count, err := app.CountRecords("journ_projects")
				if err != nil {
					return err
				}
				if count > 0 {
					return fmt.Errorf("database already has %d project(s); re-run with --force if you meant to add the demo data anyway", count)
				}
			}

			user, err := ensureUser(app, seedEmail, "Demo User")
			if err != nil {
				return fmt.Errorf("seed user: %w", err)
			}

			useCases := folio.New(app, nil)
			report, err := services.Seed(context.Background(), services.SeedUseCases{
				Projects: useCases.Projects,
				Plans:    useCases.Plans,
				Issues:   useCases.Issues,
				Entries:  useCases.Entries,
				Cycles:   useCases.Cycles,
			}, ports.Actor{UserID: domain.UserID(user.Id), Email: user.Email()})
			if err != nil {
				return err
			}

			actor := ports.Actor{UserID: domain.UserID(user.Id), Email: user.Email()}
			if err := addScenarioMembers(context.Background(), app, useCases.Projects, actor); err != nil {
				return err
			}

			fmt.Printf("seeded %s\n", report)
			fmt.Printf("sign in as %s / %s (owner)\n", seedEmail, seedPassword)
			fmt.Printf("or %s / %s (editor) and %s / %s (viewer) on the %q project\n",
				editorEmail, seedPassword, viewerEmail, seedPassword, services.ScenariosSlug)
			return nil
		},
	}
	cmd.Flags().BoolVar(&force, "force", false, "seed even when the database already has projects")

	return cmd
}

func ensureUser(app core.App, email, name string) (*core.Record, error) {
	existing, err := app.FindAuthRecordByEmail("users", email)
	if err == nil {
		existing.SetPassword(seedPassword)
		existing.SetVerified(true)
		if err := app.Save(existing); err != nil {
			return nil, err
		}
		return existing, nil
	}
	if !errors.Is(err, sql.ErrNoRows) {
		return nil, err
	}

	collection, err := app.FindCollectionByNameOrId("users")
	if err != nil {
		return nil, err
	}
	record := core.NewRecord(collection)
	record.SetEmail(email)
	record.SetPassword(seedPassword)
	record.SetVerified(true)
	record.Set("name", name)
	if err := app.Save(record); err != nil {
		return nil, err
	}
	return record, nil
}

// addScenarioMembers gives the scenarios project a read-only and a read-write
// member, so a screen can be checked as someone who may not change things.
func addScenarioMembers(ctx context.Context, app core.App, projects ports.ProjectUseCase, owner ports.Actor) error {
	project, err := projects.GetProject(ctx, owner, services.ScenariosSlug)
	if err != nil {
		return fmt.Errorf("scenarios project: %w", err)
	}
	for _, member := range []struct {
		email, name string
		role        domain.Role
	}{
		{editorEmail, "Demo Editor", domain.RoleEditor},
		{viewerEmail, "Demo Viewer", domain.RoleViewer},
	} {
		if _, err := ensureUser(app, member.email, member.name); err != nil {
			return fmt.Errorf("%s: %w", member.email, err)
		}
		if _, err := projects.AddMember(ctx, owner, project.ID, member.email, member.role); err != nil && !errors.Is(err, domain.ErrConflict) {
			return fmt.Errorf("add %s: %w", member.email, err)
		}
	}
	return nil
}
