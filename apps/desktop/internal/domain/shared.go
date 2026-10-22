package domain

type Shared struct {
	Kind, Label string
	Issue       Issue
	Plan        Plan
	Tickets     []Issue
	Plans       []Plan
	Docs        []Entry
	Journal     []Entry
}
