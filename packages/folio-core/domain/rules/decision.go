package rules

import (
	"fmt"
	"slices"
	"time"

	"folio/folio-core/domain"
)

const DecisionItemsMax = 20

var decisionTransitions = map[domain.DecisionStatus][]domain.DecisionStatus{
	domain.DecisionProposed: {domain.DecisionAccepted, domain.DecisionRejected},
	domain.DecisionAccepted: {domain.DecisionDeprecated, domain.DecisionSuperseded},
}

func validDecisionStatus(s domain.DecisionStatus) bool {
	switch s {
	case domain.DecisionProposed, domain.DecisionAccepted, domain.DecisionRejected,
		domain.DecisionDeprecated, domain.DecisionSuperseded:
		return true
	}
	return false
}

func ValidateDecision(d domain.Decision) error {
	if err := ValidateSlug("slug", d.Slug); err != nil {
		return err
	}
	if d.Number < 1 {
		return domain.Invalid("number", "must be 1 or greater")
	}
	if !validDecisionStatus(d.Status) {
		return domain.Invalid("status", "must be one of proposed, accepted, rejected, deprecated, superseded")
	}
	if d.Version < 1 {
		return domain.Invalid("version", "must be 1 or greater")
	}
	if d.Supersedes != "" && d.Supersedes == d.ID {
		return domain.Invalid("supersedes", "a decision cannot supersede itself")
	}
	if d.Status == domain.DecisionSuperseded && d.SupersededBy == "" {
		return domain.Invalid("superseded_by", "a superseded decision names its replacement")
	}
	if d.Status != domain.DecisionSuperseded && d.SupersededBy != "" {
		return domain.Invalid("superseded_by", "only a superseded decision names a replacement")
	}
	return ValidateDecisionContent(d.Content)
}

func ValidateDecisionContent(c domain.DecisionContent) error {
	if err := required("title", c.Title, TitleMaxLen); err != nil {
		return err
	}
	if err := optional("context", c.Context, BodyMaxLen); err != nil {
		return err
	}
	if err := required("outcome", c.Outcome, MessageMaxLen); err != nil {
		return err
	}
	if err := optional("why", c.Why, BodyMaxLen); err != nil {
		return err
	}
	for field, items := range map[string][]string{
		"drivers": c.Drivers, "positive": c.Positive, "negative": c.Negative,
	} {
		if err := requiredItems(field, items, DescrMaxLen); err != nil {
			return err
		}
	}
	if err := requiredItems("links", c.Links, LinkMaxLen); err != nil {
		return err
	}
	return validateDecisionOptions(c)
}

func validateDecisionOptions(c domain.DecisionContent) error {
	if len(c.Options) == 0 {
		if c.Chosen != "" {
			return domain.Invalid("chosen", "names an option, and there are none")
		}
		return nil
	}
	if len(c.Options) < OptionsMin || len(c.Options) > OptionsMax {
		return domain.Invalid("options", "must be empty or hold 2 to 4 options")
	}
	keys := make(map[string]bool, len(c.Options))
	for _, o := range c.Options {
		if err := required("options.key", o.Key, 1); err != nil {
			return err
		}
		if keys[o.Key] {
			return domain.Invalid("options.key", o.Key+" is used twice")
		}
		keys[o.Key] = true
		if err := required("options.text", o.Text, TitleMaxLen); err != nil {
			return err
		}
		if err := requiredItems("options.pros", o.Pros, ExploreItemMaxLen); err != nil {
			return err
		}
		if err := requiredItems("options.cons", o.Cons, ExploreItemMaxLen); err != nil {
			return err
		}
	}
	if c.Chosen != "" && !keys[c.Chosen] {
		return domain.Invalid("chosen", "must name one of the options")
	}
	return nil
}

func requiredItems(field string, items []string, max int) error {
	if len(items) > DecisionItemsMax {
		return domain.Invalid(field, fmt.Sprintf("at most %d items", DecisionItemsMax))
	}
	for _, item := range items {
		if err := required(field, item, max); err != nil {
			return err
		}
	}
	return nil
}

func CanTransitionDecision(from, to domain.DecisionStatus) error {
	if slices.Contains(decisionTransitions[from], to) {
		return nil
	}
	return domain.Invalid("status", fmt.Sprintf("a %s decision cannot become %s", from, to))
}

func CheckDecisionRevisable(d domain.Decision) error {
	if d.Status != domain.DecisionProposed {
		return fmt.Errorf("%w: the decision is %s and cannot change; supersede it with a new one", domain.ErrConflict, d.Status)
	}
	return nil
}

func snapshot(d domain.Decision, author domain.UserID, now time.Time) (domain.Decision, domain.DecisionVersion) {
	d.Version++
	d.UpdatedAt = now
	return d, domain.DecisionVersion{
		DecisionID: d.ID,
		Version:    d.Version,
		Status:     d.Status,
		Content:    d.Content,
		Author:     author,
		CreatedAt:  now,
	}
}

func ReviseDecision(d domain.Decision, content domain.DecisionContent, author domain.UserID, now time.Time) (domain.Decision, domain.DecisionVersion, error) {
	if err := CheckDecisionRevisable(d); err != nil {
		return d, domain.DecisionVersion{}, err
	}
	if err := ValidateDecisionContent(content); err != nil {
		return d, domain.DecisionVersion{}, err
	}
	d.Content = content
	next, version := snapshot(d, author, now)
	return next, version, nil
}

func DecideDecision(d domain.Decision, to domain.DecisionStatus, decider domain.UserID, now time.Time) (domain.Decision, domain.DecisionVersion, error) {
	if decider != d.CreatedBy {
		return d, domain.DecisionVersion{}, fmt.Errorf("%w: only the creator of a decision changes its status", domain.ErrForbidden)
	}
	if to == domain.DecisionSuperseded {
		return d, domain.DecisionVersion{}, domain.Invalid("status", "accept a replacement that supersedes this decision instead")
	}
	if err := CanTransitionDecision(d.Status, to); err != nil {
		return d, domain.DecisionVersion{}, err
	}
	d.Status = to
	if to == domain.DecisionAccepted || to == domain.DecisionRejected {
		at := now
		d.DecidedAt = &at
	}
	next, version := snapshot(d, decider, now)
	return next, version, nil
}

func SupersedeDecision(old, replacement domain.Decision, decider domain.UserID, now time.Time) (domain.Decision, domain.DecisionVersion, error) {
	if replacement.Supersedes != old.ID {
		return old, domain.DecisionVersion{}, domain.Invalid("supersedes", "the replacement does not name this decision")
	}
	if replacement.ProjectID != old.ProjectID {
		return old, domain.DecisionVersion{}, domain.Invalid("supersedes", "a decision is superseded only within its project")
	}
	if err := CanTransitionDecision(old.Status, domain.DecisionSuperseded); err != nil {
		return old, domain.DecisionVersion{}, err
	}
	old.Status = domain.DecisionSuperseded
	old.SupersededBy = replacement.ID
	next, version := snapshot(old, decider, now)
	return next, version, nil
}

func DecisionRef(number int) string {
	return fmt.Sprintf("ADR-%04d", number)
}

func DecisionFileName(d domain.Decision) string {
	return fmt.Sprintf("%04d-%s.md", d.Number, d.Slug)
}
