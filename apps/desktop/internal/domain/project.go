package domain

import "time"

type Role string

const (
	RoleOwner  Role = "owner"
	RoleEditor Role = "editor"
	RoleViewer Role = "viewer"
)

type Member struct {
	UserID string
	Email  string
	Name   string
	Role   Role
}

type Project struct {
	ID        string
	DomainID  string
	Ref       string
	Slug      string
	Name      string
	Descr     string
	Archived  bool
	Role      Role
	Members   []Member
	CreatedAt time.Time
	UpdatedAt time.Time
}
