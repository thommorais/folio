package remote

import (
	"context"
	"net/http"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

var _ ports.DirectoryRepository = (*Client)(nil)

type clientView struct {
	ID        string `json:"id"`
	Slug      string `json:"slug"`
	Name      string `json:"name"`
	Descr     string `json:"descr"`
	CreatedAt string `json:"created_at"`
	UpdatedAt string `json:"updated_at"`
}

type domainView struct {
	ID         string       `json:"id"`
	ClientID   string       `json:"client_id"`
	ClientSlug string       `json:"client_slug"`
	Slug       string       `json:"slug"`
	Name       string       `json:"name"`
	Descr      string       `json:"descr"`
	Members    []memberView `json:"members"`
	CreatedAt  string       `json:"created_at"`
	UpdatedAt  string       `json:"updated_at"`
}

func (c *Client) Clients(ctx context.Context) ([]domain.Client, error) {
	var body struct {
		Clients []clientView `json:"clients"`
	}
	if err := c.do(ctx, http.MethodGet, "/api/folio/clients", nil, &body); err != nil {
		return nil, err
	}

	clients := make([]domain.Client, len(body.Clients))
	for i, v := range body.Clients {
		clients[i] = domain.Client{
			ID:        v.ID,
			Slug:      v.Slug,
			Name:      v.Name,
			Descr:     v.Descr,
			CreatedAt: parseTime(v.CreatedAt),
			UpdatedAt: parseTime(v.UpdatedAt),
		}
	}
	return clients, nil
}

func (c *Client) Domains(ctx context.Context) ([]domain.Domain, error) {
	var body struct {
		Domains []domainView `json:"domains"`
	}
	if err := c.do(ctx, http.MethodGet, "/api/folio/domains", nil, &body); err != nil {
		return nil, err
	}

	domains := make([]domain.Domain, len(body.Domains))
	for i, v := range body.Domains {
		domains[i] = domain.Domain{
			ID:         v.ID,
			ClientID:   v.ClientID,
			ClientSlug: v.ClientSlug,
			Slug:       v.Slug,
			Name:       v.Name,
			Descr:      v.Descr,
			Members:    toMembers(v.Members),
			CreatedAt:  parseTime(v.CreatedAt),
			UpdatedAt:  parseTime(v.UpdatedAt),
		}
	}
	return domains, nil
}
