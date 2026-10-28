package domain

type FeedbackStatus string

const (
	FeedbackOpen      FeedbackStatus = "open"
	FeedbackResolved  FeedbackStatus = "resolved"
	FeedbackDismissed FeedbackStatus = "dismissed"
)

type CorrectionStatus string

const (
	CorrectionPending   CorrectionStatus = "pending"
	CorrectionAccepted  CorrectionStatus = "accepted"
	CorrectionDismissed CorrectionStatus = "dismissed"
)

type ProjectSite struct {
	ID        ProjectSiteID
	ProjectID ProjectID
	Host      string
}

type FeedbackAnchor struct {
	XPath   string
	OffsetX float64
	OffsetY float64
	Page    string
}

type FeedbackMessage struct {
	ID        FeedbackMessageID
	ProjectID ProjectID
	ThreadID  FeedbackThreadID
	WidgetID  string
	Author    UserID
	Content   string
	CreatedMs int64
	UpdatedMs int64
}

type FeedbackThread struct {
	ID        FeedbackThreadID
	ProjectID ProjectID
	WidgetID  string
	Host      string
	Anchor    FeedbackAnchor
	Status    FeedbackStatus
	IssueID   IssueID
	Author    UserID
	CreatedMs int64
	UpdatedMs int64
	Messages  []FeedbackMessage
}

type FeedbackCorrection struct {
	ID        FeedbackCorrectionID
	ProjectID ProjectID
	DocID     FeedbackDocID
	WidgetID  string
	Author    UserID
	Content   string
	Status    CorrectionStatus
	CreatedMs int64
	UpdatedMs int64
}

type FeedbackDoc struct {
	ID          FeedbackDocID
	ProjectID   ProjectID
	WidgetID    string
	Host        string
	Anchor      FeedbackAnchor
	Status      FeedbackStatus
	IssueID     IssueID
	Author      UserID
	Content     string
	CreatedMs   int64
	UpdatedMs   int64
	Corrections []FeedbackCorrection
}

type FeedbackPage struct {
	Threads []FeedbackThread
	Docs    []FeedbackDoc
}
