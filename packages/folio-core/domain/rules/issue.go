package rules

import (
	"fmt"
	"sort"
	"strconv"
	"strings"
	"time"

	"folio/folio-core/domain"
)

// ApplyLinks attaches each issue's dependency and related links and recomputes
// Blocked. The parent is stored on the issue and left as it is. A link to
// an issue outside the set does not block: an unresolvable dependency should
// not freeze work.
func ApplyLinks(issues []domain.Issue, links []domain.IssueLink) {
	byID := make(map[domain.IssueID]*domain.Issue, len(issues))
	for i := range issues {
		issues[i].DependsOn = nil
		issues[i].RelatedTo = nil
		issues[i].Blocked = false
		byID[issues[i].ID] = &issues[i]
	}

	for _, l := range links {
		switch l.Kind {
		case domain.LinkBlocks:
			if blocked, ok := byID[l.To]; ok {
				blocked.DependsOn = append(blocked.DependsOn, l.From)
			}
		case domain.LinkRelates:
			if a, ok := byID[l.From]; ok {
				a.RelatedTo = append(a.RelatedTo, l.To)
			}
			if b, ok := byID[l.To]; ok {
				b.RelatedTo = append(b.RelatedTo, l.From)
			}
		}
	}

	for _, issue := range byID {
		for _, dep := range issue.DependsOn {
			blocker, ok := byID[dep]
			if ok && !blocker.Archived && !blocker.Status.IsTerminal() {
				issue.Blocked = true
				break
			}
		}
	}
}

// CheckNoParentCycle rejects putting child under parent when parent already
// sits somewhere below child. An empty parent clears the link and cannot loop.
func CheckNoParentCycle(child, parent domain.IssueID, issues []domain.Issue) error {
	if parent == "" {
		return nil
	}
	if child == parent {
		return domain.Invalid("parent", "an issue cannot be its own parent")
	}

	parentOf := make(map[domain.IssueID]domain.IssueID, len(issues))
	for _, i := range issues {
		parentOf[i.ID] = i.ParentID
	}

	seen := map[domain.IssueID]bool{}
	for next := parent; next != "" && !seen[next]; next = parentOf[next] {
		if next == child {
			return domain.Invalid("parent", "introduces a parent cycle")
		}
		seen[next] = true
	}
	return nil
}

// SortByScore orders issues by value per unit of effort, highest first. Ties
// keep a stable order by id so a listing does not shuffle between reads.
func SortByScore(issues []domain.Issue) {
	sort.SliceStable(issues, func(a, b int) bool {
		sa, sb := issues[a].Score(), issues[b].Score()
		if sa != sb {
			return sa > sb
		}
		return issues[a].ID < issues[b].ID
	})
}

// CheckNoLinkCycle rejects a link that would close a loop of the same kind.
func CheckNoLinkCycle(from, to domain.IssueID, kind domain.LinkKind, links []domain.IssueLink) error {
	if from == to {
		return domain.Invalid("link", "an issue cannot link to itself")
	}

	next := make(map[domain.IssueID][]domain.IssueID)
	for _, l := range links {
		if l.Kind == kind {
			next[l.From] = append(next[l.From], l.To)
		}
	}
	next[from] = append(next[from], to)

	seen := make(map[domain.IssueID]bool, len(next))
	var walk func(domain.IssueID) bool
	walk = func(id domain.IssueID) bool {
		if id == from {
			return true
		}
		if seen[id] {
			return false
		}
		seen[id] = true
		for _, n := range next[id] {
			if walk(n) {
				return true
			}
		}
		return false
	}

	if walk(to) {
		return domain.Invalid("link", "introduces a "+string(kind)+" cycle")
	}
	return nil
}

var issueStatuses = map[domain.IssueStatus]bool{
	domain.IssueOpen: true, domain.IssueInProgress: true, domain.IssueBlocked: true,
	domain.IssuePending: true, domain.IssueDone: true, domain.IssueCancelled: true,
}

func CanTransitionIssue(from, to domain.IssueStatus) error {
	if !issueStatuses[to] {
		return domain.Invalid("status", "must be one of open, in_progress, blocked, pending, done, cancelled")
	}
	if from == to {
		return nil
	}
	if from == domain.IssueCancelled {
		return domain.Invalid("status", "a cancelled issue cannot be reopened; create a new one instead")
	}
	return nil
}

func ValidateIssue(i domain.Issue) error {
	if i.ProjectID == "" {
		return domain.Invalid("project", "is required")
	}
	if i.Kind != domain.IssueTicket {
		return domain.Invalid("kind", "must be ticket")
	}
	if err := ValidateSlug("slug", i.Slug); err != nil {
		return err
	}
	if err := required("title", i.Title, TitleMaxLen); err != nil {
		return err
	}
	if !issueStatuses[i.Status] {
		return domain.Invalid("status", "must be one of open, in_progress, blocked, pending, done, cancelled")
	}
	if i.Size != 0 && !i.Size.Valid() {
		return domain.Invalid("size", "must be one of 1, 2, 3, 5, 8")
	}
	if err := optional("note", i.Note, TitleMaxLen); err != nil {
		return err
	}
	if strings.ContainsAny(i.Note, "\r\n") {
		return domain.Invalid("note", "must be one line")
	}
	return optional("resolution", i.Resolution, TitleMaxLen)
}

func ApplyNote(i domain.Issue, note string, now time.Time) domain.Issue {
	i.Note = strings.TrimSpace(note)
	i.NoteAt = nil
	if i.Note != "" {
		i.NoteAt = &now
	}
	return i
}

func ApplyIssueStatus(i domain.Issue, to domain.IssueStatus) domain.Issue {
	if i.Status.IsTerminal() && !to.IsTerminal() {
		i.Resolution = ""
		i.ResolutionEntry = ""
	}
	i.Status = to
	return i
}

func KeepsResolution(current domain.Issue, resolution *string, to *domain.IssueStatus) (bool, error) {
	if resolution == nil || !current.Status.IsTerminal() || current.Resolution == "" {
		return false, nil
	}
	if to != nil && !to.IsTerminal() {
		return false, nil
	}
	if strings.TrimSpace(*resolution) == current.Resolution {
		return true, nil
	}
	return false, fmt.Errorf("%w: the ticket is resolved as %q; reopen it to change the answer", domain.ErrConflict, current.Resolution)
}

func CheckResolvedIssue(i domain.Issue, to domain.IssueStatus) error {
	if !to.IsTerminal() || i.Wayfinder == "" || i.Wayfinder == domain.WayfinderMap {
		return nil
	}
	if strings.TrimSpace(i.Resolution) == "" {
		return domain.Invalid("resolution", "is required to close a "+string(i.Wayfinder)+" ticket: record the answer")
	}
	return nil
}

func CheckChildrenClosed(to domain.IssueStatus, children []domain.Issue) error {
	if !to.IsTerminal() {
		return nil
	}
	open := 0
	for _, child := range children {
		if !child.Status.IsTerminal() {
			open++
		}
	}
	if open > 0 {
		return domain.Invalid("status", strconv.Itoa(open)+" child issue(s) are still open; finish or cancel them first")
	}
	return nil
}

func ProgressOfIssues(issues []domain.Issue) domain.Progress {
	var p domain.Progress
	for _, i := range issues {
		if i.Status == domain.IssueCancelled {
			continue
		}
		p.Total++
		if i.Status == domain.IssueDone {
			p.Done++
		}
	}
	return p
}

func NextIssuePosition(issues []domain.Issue) int {
	max := 0
	for _, i := range issues {
		if i.Position > max {
			max = i.Position
		}
	}
	return max + 1
}

func Takeable(children []domain.Issue) []domain.Issue {
	out := make([]domain.Issue, 0, len(children))
	for _, child := range children {
		if child.Status.IsTerminal() || child.Assignee != "" || child.Blocked {
			continue
		}
		out = append(out, child)
	}
	sort.SliceStable(out, func(i, j int) bool { return out[i].CreatedAt.Before(out[j].CreatedAt) })
	return out
}
