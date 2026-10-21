package remote

import (
	"context"
	"net/http"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

var _ ports.ProjectRepository = (*Client)(nil)

type memberView struct {
	UserID string `json:"user_id"`
	Email  string `json:"email"`
	Name   string `json:"name"`
	Role   string `json:"role"`
}

type projectView struct {
	ID        string       `json:"id"`
	DomainID  string       `json:"domain_id"`
	Ref       string       `json:"ref"`
	Slug      string       `json:"slug"`
	Name      string       `json:"name"`
	Descr     string       `json:"descr"`
	Archived  bool         `json:"archived"`
	Role      string       `json:"role"`
	Members   []memberView `json:"members"`
	CreatedAt string       `json:"created_at"`
	UpdatedAt string       `json:"updated_at"`
}

func (v projectView) toDomain() domain.Project {
	members := toMembers(v.Members)
	return domain.Project{
		ID:        v.ID,
		DomainID:  v.DomainID,
		Ref:       v.Ref,
		Slug:      v.Slug,
		Name:      v.Name,
		Descr:     v.Descr,
		Archived:  v.Archived,
		Role:      domain.Role(v.Role),
		Members:   members,
		CreatedAt: parseTime(v.CreatedAt),
		UpdatedAt: parseTime(v.UpdatedAt),
	}
}

func (c *Client) List(ctx context.Context, includeArchived bool) ([]domain.Project, error) {
	path := "/api/folio/projects"
	if includeArchived {
		path += "?archived=true"
	}

	var body struct {
		Projects []projectView `json:"projects"`
	}
	if err := c.do(ctx, http.MethodGet, path, nil, &body); err != nil {
		return nil, err
	}

	projects := make([]domain.Project, len(body.Projects))
	for i, v := range body.Projects {
		projects[i] = v.toDomain()
	}
	return projects, nil
}

func toMembers(views []memberView) []domain.Member {
	members := make([]domain.Member, len(views))
	for i, m := range views {
		members[i] = domain.Member{UserID: m.UserID, Email: m.Email, Name: m.Name, Role: domain.Role(m.Role)}
	}
	return members
}
