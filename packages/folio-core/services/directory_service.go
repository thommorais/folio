package services

import (
	"context"
	"slices"
	"strings"

	"folio/folio-core/domain"
	"folio/folio-core/domain/rules"
	"folio/folio-core/ports"
)

type ClientService struct {
	repo  ports.ClientRepository
	clock ports.Clock
}

func NewClientService(repo ports.ClientRepository, clock ports.Clock) *ClientService {
	return &ClientService{repo: repo, clock: clock}
}

var _ ports.ClientUseCase = (*ClientService)(nil)

func (s *ClientService) ListClients(ctx context.Context, actor ports.Actor) ([]domain.Client, error) {
	return s.repo.List(ctx, actor.UserID)
}

func (s *ClientService) UpdateClient(ctx context.Context, actor ports.Actor, ref string, in ports.UpdateClientInput) (domain.Client, error) {
	c, err := resolveClient(ctx, s.repo, ref)
	if err != nil {
		return domain.Client{}, err
	}
	if !actor.Superuser && !rules.CanAdminClient(c, actor.UserID) {
		visible, err := s.repo.List(ctx, actor.UserID)
		if err != nil {
			return domain.Client{}, err
		}
		if slices.ContainsFunc(visible, func(v domain.Client) bool { return v.ID == c.ID }) {
			return domain.Client{}, domain.ErrForbidden
		}
		return domain.Client{}, domain.ErrNotFound
	}

	if in.Slug != nil {
		c.Slug = strings.TrimSpace(*in.Slug)
	}
	if in.Name != nil {
		c.Name = strings.TrimSpace(*in.Name)
	}
	if in.Site != nil {
		c.Site = strings.TrimSpace(*in.Site)
	}
	if in.Logo != nil {
		c.Logo = strings.TrimSpace(*in.Logo)
	}
	if in.Descr != nil {
		c.Descr = *in.Descr
	}
	if err := rules.ValidateClient(c); err != nil {
		return domain.Client{}, err
	}
	c.UpdatedAt = s.clock.Now()
	return s.repo.Update(ctx, c)
}

func resolveClient(ctx context.Context, repo ports.ClientRepository, ref string) (domain.Client, error) {
	c, err := repo.GetByID(ctx, domain.ClientID(ref))
	if err == nil || !notFound(err) {
		return c, err
	}
	return repo.GetBySlug(ctx, ref)
}

type DomainService struct {
	repo     ports.DomainRepository
	clients  ports.ClientRepository
	projects ports.ProjectUseCase
	ids      ports.IDGenerator
	clock    ports.Clock
}

const DefaultProjectName = "default"

func NewDomainService(repo ports.DomainRepository, clients ports.ClientRepository, projects ports.ProjectUseCase, ids ports.IDGenerator, clock ports.Clock) *DomainService {
	return &DomainService{repo: repo, clients: clients, projects: projects, ids: ids, clock: clock}
}

var _ ports.DomainUseCase = (*DomainService)(nil)

func (s *DomainService) ListDomains(ctx context.Context, actor ports.Actor) ([]domain.Domain, error) {
	return s.repo.List(ctx, actor.UserID)
}

func (s *DomainService) CreateDomain(ctx context.Context, actor ports.Actor, clientRef string, in ports.CreateDomainInput) (domain.Domain, error) {
	c, err := resolveClient(ctx, s.clients, clientRef)
	if err != nil {
		return domain.Domain{}, err
	}
	if !actor.Superuser && !rules.CanAdminClient(c, actor.UserID) {
		visible, err := s.clients.List(ctx, actor.UserID)
		if err != nil {
			return domain.Domain{}, err
		}
		if slices.ContainsFunc(visible, func(v domain.Client) bool { return v.ID == c.ID }) {
			return domain.Domain{}, domain.ErrForbidden
		}
		return domain.Domain{}, domain.ErrNotFound
	}

	now := s.clock.Now()
	d := domain.Domain{
		ID:           domain.DomainID(s.ids.NewID()),
		ClientID:     c.ID,
		ClientSlug:   c.Slug,
		Slug:         strings.TrimSpace(in.Slug),
		Name:         strings.TrimSpace(in.Name),
		Descr:        in.Descr,
		ClientOwners: c.Owners,
		CreatedAt:    now,
		UpdatedAt:    now,
	}
	if d.Slug == "" {
		d.Slug = rules.Slugify(d.Name)
	}
	if err := rules.ValidateDomain(d); err != nil {
		return domain.Domain{}, err
	}

	created, err := s.repo.Create(ctx, d)
	if err != nil {
		return domain.Domain{}, err
	}
	if _, err := s.projects.CreateProject(ctx, actor, ports.CreateProjectInput{DomainID: created.ID, Name: DefaultProjectName}); err != nil {
		return domain.Domain{}, err
	}
	return created, nil
}

func (s *DomainService) UpdateDomain(ctx context.Context, actor ports.Actor, clientRef, domainRef string, in ports.UpdateDomainInput) (domain.Domain, error) {
	d, err := s.resolve(ctx, clientRef, domainRef)
	if err != nil {
		return domain.Domain{}, err
	}
	if !actor.Superuser && !rules.CanAdminDomain(d, actor.UserID) {
		visible, err := s.repo.List(ctx, actor.UserID)
		if err != nil {
			return domain.Domain{}, err
		}
		if slices.ContainsFunc(visible, func(v domain.Domain) bool { return v.ID == d.ID }) {
			return domain.Domain{}, domain.ErrForbidden
		}
		return domain.Domain{}, domain.ErrNotFound
	}

	if in.Slug != nil {
		d.Slug = strings.TrimSpace(*in.Slug)
	}
	if in.Name != nil {
		d.Name = strings.TrimSpace(*in.Name)
	}
	if in.Descr != nil {
		d.Descr = *in.Descr
	}
	if err := rules.ValidateDomain(d); err != nil {
		return domain.Domain{}, err
	}
	d.UpdatedAt = s.clock.Now()
	return s.repo.Update(ctx, d)
}

func (s *DomainService) resolve(ctx context.Context, clientRef, domainRef string) (domain.Domain, error) {
	c, err := resolveClient(ctx, s.clients, clientRef)
	if err != nil {
		return domain.Domain{}, err
	}
	d, err := s.repo.GetByID(ctx, domain.DomainID(domainRef))
	if err == nil {
		if d.ClientID != c.ID {
			return domain.Domain{}, domain.ErrNotFound
		}
		return d, nil
	}
	if !notFound(err) {
		return domain.Domain{}, err
	}
	return s.repo.GetBySlug(ctx, c.ID, domainRef)
}
