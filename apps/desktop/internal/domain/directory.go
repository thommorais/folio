package domain

import "time"

type Client struct {
	ID        string
	Slug      string
	Name      string
	Descr     string
	CreatedAt time.Time
	UpdatedAt time.Time
}

type Domain struct {
	ID         string
	ClientID   string
	ClientSlug string
	Slug       string
	Name       string
	Descr      string
	Members    []Member
	CreatedAt  time.Time
	UpdatedAt  time.Time
}
