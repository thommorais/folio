package rules

import (
	"fmt"
	"strings"
	"time"

	"folio/folio-core/domain"
)

const slugBaseMaxLen = 50

func UniqueSlug(base, fallback string, taken map[string]bool) string {
	if base == "" {
		base = fallback
	}
	if len(base) > slugBaseMaxLen {
		base = strings.TrimRight(base[:slugBaseMaxLen], "-")
	}
	if !taken[base] {
		return base
	}
	for n := 2; ; n++ {
		candidate := fmt.Sprintf("%s-%d", base, n)
		if !taken[candidate] {
			return candidate
		}
	}
}

func DecisionsFromInterview(i domain.Interview, ticket domain.Issue, author domain.UserID, now time.Time, taken map[string]bool) ([]domain.Decision, error) {
	used := make(map[string]bool, len(taken))
	for slug := range taken {
		used[slug] = true
	}
	var out []domain.Decision
	for _, q := range i.State.Questions {
		if !q.Durable || q.Status != domain.QuestionAnswered || q.Answer == nil {
			continue
		}
		slug := UniqueSlug(Slugify(q.Title), "decision", used)
		used[slug] = true
		d := domain.Decision{
			ProjectID:   ticket.ProjectID,
			Slug:        slug,
			Status:      domain.DecisionProposed,
			Version:     1,
			Content:     decisionContent(q),
			IssueID:     ticket.ID,
			InterviewID: i.ID,
			QuestionID:  q.ID,
			CreatedBy:   author,
			CreatedAt:   now,
			UpdatedAt:   now,
		}
		if err := ValidateSlug("slug", d.Slug); err != nil {
			return nil, err
		}
		if err := ValidateDecisionContent(d.Content); err != nil {
			return nil, err
		}
		out = append(out, d)
	}
	return out, nil
}

func decisionContent(q domain.Question) domain.DecisionContent {
	c := domain.DecisionContent{
		Title:    q.Title,
		Context:  questionContext(q),
		Options:  decisionOptions(q),
		Drivers:  []string{},
		Positive: []string{},
		Negative: []string{},
		Links:    []string{},
	}
	switch q.Answer.Kind {
	case domain.AnswerAccept:
		c.Chosen = q.Rec.Option
	case domain.AnswerOption:
		c.Chosen = q.Answer.Option
	case domain.AnswerText:
		c.Outcome = q.Answer.Text
	}
	for _, o := range q.Options {
		if o.Key == c.Chosen {
			c.Outcome = o.Text
		}
	}
	if c.Chosen != "" && c.Chosen == q.Rec.Option {
		c.Why = q.Rec.Why
	}
	return c
}

func decisionOptions(q domain.Question) []domain.DecisionOption {
	if len(q.Options) == 0 {
		return []domain.DecisionOption{}
	}
	rows := map[string]domain.ExploreRow{}
	if q.Explore != nil {
		for _, row := range q.Explore.Rows {
			rows[row.Option] = row
		}
	}
	out := make([]domain.DecisionOption, 0, len(q.Options))
	for _, o := range q.Options {
		option := domain.DecisionOption{Key: o.Key, Text: o.Text, Pros: []string{}, Cons: []string{}}
		if row, ok := rows[o.Key]; ok {
			option.Pros = append(option.Pros, row.Pros...)
			option.Cons = append(option.Cons, row.Cons...)
		}
		out = append(out, option)
	}
	return out
}

func questionContext(q domain.Question) string {
	var parts []string
	if body := strings.TrimSpace(q.Body); body != "" {
		parts = append(parts, body)
	}
	if len(q.Thread) > 0 {
		lines := make([]string, 0, len(q.Thread))
		for _, m := range q.Thread {
			lines = append(lines, fmt.Sprintf("- %s: %s", m.Who, strings.TrimSpace(m.Text)))
		}
		parts = append(parts, "Discussion:\n\n"+strings.Join(lines, "\n"))
	}
	return strings.Join(parts, "\n\n")
}
