package domain

import "time"

type Review struct {
	ID     string
	Repo   string
	Dir    string
	Goal   string
	Status string
	At     time.Time
}

func (r Review) Waiting() bool {
	return r.Status == "awaiting_human" || r.Status == "needs_human"
}
