package rules

import (
	"errors"
	"net"
	"regexp"
	"strings"

	"folio/folio-core/domain"
)

const (
	HostMaxLen            = 253
	PageMaxLen            = 2000
	WidgetIDMaxLen        = 64
	FeedbackContentMaxLen = 20000
	AnchorMaxBytes        = 20000
)

func NormalizeHost(value string) string {
	host := strings.ToLower(strings.TrimSpace(value))
	if i := strings.Index(host, "://"); i >= 0 {
		host = host[i+3:]
	}
	if i := strings.IndexAny(host, "/?#"); i >= 0 {
		host = host[:i]
	}
	if i := strings.LastIndex(host, "@"); i >= 0 {
		host = host[i+1:]
	}
	if strings.HasPrefix(host, "[") {
		if end := strings.Index(host, "]"); end >= 0 {
			return host[1:end]
		}
	}
	if i := strings.LastIndex(host, ":"); i >= 0 {
		host = host[:i]
	}
	return strings.TrimSuffix(host, ".")
}

var hostLabel = regexp.MustCompile(`^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?$`)

func ValidateHost(host string) error {
	if host == "" {
		return domain.Invalid("host", "is required")
	}
	if len(host) > HostMaxLen {
		return domain.Invalid("host", "is too long")
	}
	if net.ParseIP(host) != nil {
		return nil
	}
	for _, label := range strings.Split(host, ".") {
		if !hostLabel.MatchString(label) {
			return domain.Invalid("host", "must be a hostname such as app.example.com")
		}
	}
	return nil
}

func ValidateFeedbackThread(t domain.FeedbackThread) error {
	if err := validateWidgetID("widget_id", t.WidgetID); err != nil {
		return err
	}
	if err := required("host", t.Host, HostMaxLen); err != nil {
		return err
	}
	if err := validateAnchor(t.Anchor); err != nil {
		return err
	}
	if len(t.Messages) == 0 {
		return domain.Invalid("messages", "needs a first message")
	}
	for _, m := range t.Messages {
		if err := ValidateFeedbackMessage(m); err != nil {
			var invalid domain.ValidationError
			if errors.As(err, &invalid) {
				return domain.Invalid("message."+invalid.Field, invalid.Reason)
			}
			return err
		}
	}
	return nil
}

func ValidateFeedbackMessage(m domain.FeedbackMessage) error {
	if err := validateWidgetID("widget_id", m.WidgetID); err != nil {
		return err
	}
	if err := required("content", m.Content, FeedbackContentMaxLen); err != nil {
		return err
	}
	if m.CreatedMs <= 0 {
		return domain.Invalid("created_ms", "is required")
	}
	return nil
}

func ValidateFeedbackDoc(d domain.FeedbackDoc) error {
	if err := validateWidgetID("widget_id", d.WidgetID); err != nil {
		return err
	}
	if err := required("host", d.Host, HostMaxLen); err != nil {
		return err
	}
	if err := validateAnchor(d.Anchor); err != nil {
		return err
	}
	if err := required("content", d.Content, FeedbackContentMaxLen); err != nil {
		return err
	}
	if d.CreatedMs <= 0 {
		return domain.Invalid("created_ms", "is required")
	}
	return nil
}

func ValidateFeedbackCorrection(c domain.FeedbackCorrection) error {
	if err := validateWidgetID("widget_id", c.WidgetID); err != nil {
		return err
	}
	if err := required("content", c.Content, FeedbackContentMaxLen); err != nil {
		return err
	}
	switch c.Status {
	case domain.CorrectionPending, domain.CorrectionAccepted, domain.CorrectionDismissed:
	default:
		return domain.Invalid("status", "must be pending, accepted or dismissed")
	}
	if c.CreatedMs <= 0 {
		return domain.Invalid("created_ms", "is required")
	}
	return nil
}

func ResolveFeedback(resolved bool) domain.FeedbackStatus {
	if resolved {
		return domain.FeedbackResolved
	}
	return domain.FeedbackOpen
}

func validateWidgetID(field, id string) error {
	if id == "" {
		return domain.Invalid(field, "is required")
	}
	if len(id) > WidgetIDMaxLen {
		return domain.Invalid(field, "is too long")
	}
	return nil
}

func validateAnchor(a domain.FeedbackAnchor) error {
	if err := required("anchor.xpath", a.XPath, AnchorMaxBytes); err != nil {
		return err
	}
	if err := required("anchor.page", a.Page, PageMaxLen); err != nil {
		return err
	}
	for _, ratio := range []float64{a.OffsetX, a.OffsetY} {
		if ratio < 0 || ratio > 1 {
			return domain.Invalid("anchor.offset", "must be between 0 and 1")
		}
	}
	return nil
}
