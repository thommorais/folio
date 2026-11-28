package domain

// Named types (not aliases) for every identifier: passing a ProjectID where a
// PlanID is expected is a compile error, which catches wiring mistakes that
// string-typed IDs would let through silently.
type (
	ClientID    string
	DomainID    string
	ProjectID   string
	IssueID     string
	EntryID     string
	TagID       string
	PlanID      string
	TicketID    string
	ShareID     string
	KnowledgeID string
	InterviewID string
	EventID     string

	DecisionID        string
	DecisionVersionID string

	ProjectSiteID        string
	FeedbackThreadID     string
	FeedbackMessageID    string
	FeedbackDocID        string
	FeedbackCorrectionID string

	TicketLogID string
	PlanLogID   string
	JournalID   string
	DocID       string
	UserID      string
)
