package domain

import "time"

type Knowledge struct {
	ID        string
	Slug      string
	Title     string
	Body      string
	Tags      []string
	CreatedAt time.Time
	UpdatedAt time.Time
}

type SearchHit struct {
	Kind        string `json:"kind"`
	ID          string `json:"id"`
	Slug        string `json:"slug"`
	Title       string `json:"title"`
	Snippet     string `json:"snippet"`
	ClientSlug  string `json:"client_slug"`
	DomainSlug  string `json:"domain_slug"`
	ProjectSlug string `json:"project_slug"`
}
