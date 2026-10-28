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
