package review

import (
	"encoding/json"
	"errors"
	"fmt"
	"slices"
	"strings"

	"folio/review/internal/store"
)

const (
	AgentA = "agent_a"
	AgentB = "agent_b"
	Human  = "human"
	Tool   = "folio-review"
)

var agents = []string{AgentA, AgentB}

const (
	Started    = "review_started"
	Verified   = "verification_recorded"
	Evidenced  = "evidence_recorded"
	Submitted  = "finding_submitted"
	Discovered = "discovery_completed"
	Assessed   = "assessment_submitted"
	Disposed   = "disposition_set"
	SignedOff  = "agent_signed_off"
	Exhausted  = "budget_exhausted"
	Replaced   = "snapshot_replaced"
	Decided    = "decision_recorded"
)

type Status string

const (
	InReview          Status = "in_review"
	Incomplete        Status = "incomplete"
	Disputed          Status = "disputed"
	AwaitingHuman     Status = "awaiting_human"
	NeedsHuman        Status = "needs_human"
	AcceptedConsensus Status = "accepted_consensus"
	AcceptedOverride  Status = "accepted_override"
	Rejected          Status = "rejected"
	Cancelled         Status = "cancelled"
	Stale             Status = "stale"
)

type Stance string

const (
	Confirmed     Stance = "confirmed"
	Disputes      Stance = "disputed"
	NeedsEvidence Stance = "needs_evidence"
)

type Disposition string

const (
	Open         Disposition = "open"
	Fixed        Disposition = "fixed"
	Dismissed    Disposition = "dismissed"
	AcceptedRisk Disposition = "accepted_risk"
	Obsolete     Disposition = "obsolete"
)

type Outcome string

const (
	Accept Outcome = "accept"
	Reject Outcome = "reject"
	Cancel Outcome = "cancel"
)

type StartedPayload struct {
	Snapshot string   `json:"snapshot"`
	Base     string   `json:"base"`
	Head     string   `json:"head"`
	Excluded []string `json:"excluded,omitempty"`
	Goal     string   `json:"goal,omitempty"`
	Ticket   string   `json:"ticket,omitempty"`
	Plan     string   `json:"plan,omitempty"`
}

type VerifiedPayload struct {
	Snapshot string            `json:"snapshot"`
	Checks   map[string]string `json:"checks"`
	Required []string          `json:"required"`
}

type Evidence struct {
	ID       string `json:"id"`
	Snapshot string `json:"snapshot"`
	Kind     string `json:"kind"`
	Ref      string `json:"ref"`
}

type Citation struct {
	File string `json:"file"`
	Line int    `json:"line,omitempty"`
	Text string `json:"text"`
}

type Location struct {
	File   string `json:"file"`
	Symbol string `json:"symbol,omitempty"`
	Line   int    `json:"line,omitempty"`
}

type Finding struct {
	ID          string            `json:"id"`
	Snapshot    string            `json:"snapshot"`
	Category    string            `json:"category"`
	Severity    string            `json:"severity"`
	Claim       string            `json:"claim"`
	Trigger     string            `json:"trigger"`
	Impact      string            `json:"impact"`
	Location    Location          `json:"location"`
	Evidence    []string          `json:"evidence,omitempty"`
	Citations   []Citation        `json:"citations,omitempty"`
	Reproduced  bool              `json:"reproduced,omitempty"`
	Author      string            `json:"author,omitempty"`
	Disposition Disposition       `json:"disposition,omitempty"`
	Stances     map[string]Stance `json:"stances,omitempty"`
}

type Run struct {
	Model  string `json:"model"`
	Prompt string `json:"prompt"`
	Schema string `json:"schema"`
}

type DiscoveryPayload struct {
	Snapshot string   `json:"snapshot"`
	Findings []string `json:"findings"`
	Run      Run      `json:"run"`
}

type Assessment struct {
	Finding   string     `json:"finding"`
	Snapshot  string     `json:"snapshot"`
	Stance    Stance     `json:"stance"`
	Rationale string     `json:"rationale,omitempty"`
	Evidence  []string   `json:"evidence,omitempty"`
	Citations []Citation `json:"citations,omitempty"`
	Run       *Run       `json:"run,omitempty"`
}

type DispositionPayload struct {
	Finding     string      `json:"finding"`
	Disposition Disposition `json:"disposition"`
	Evidence    []string    `json:"evidence,omitempty"`
	Reason      string      `json:"reason,omitempty"`
}

type SignOffPayload struct {
	Snapshot string `json:"snapshot"`
}

type ExhaustedPayload struct {
	Reason string `json:"reason"`
}

type ReplacedPayload struct {
	Snapshot string `json:"snapshot"`
}

type Comment struct {
	File string `json:"file"`
	Line int    `json:"line"`
	Side string `json:"side"`
	Code string `json:"code,omitempty"`
	Text string `json:"text"`
}

type DecisionPayload struct {
	Snapshot string    `json:"snapshot"`
	Outcome  Outcome   `json:"outcome"`
	Reason   string    `json:"reason,omitempty"`
	Comments []Comment `json:"comments,omitempty"`
	By       string    `json:"by,omitempty"`
}

type Review struct {
	Start        StartedPayload
	Snapshot     string
	Revision     int
	Verification *VerifiedPayload
	Findings     []*Finding
	Evidence     map[string]Evidence
	Discoveries  map[string]DiscoveryPayload
	SignOffs     map[string]string
	Exhausted    bool
	Decision     *DecisionPayload
	started      bool
}

func Fold(events []store.Event) (Review, error) {
	r := Review{Evidence: map[string]Evidence{}, Discoveries: map[string]DiscoveryPayload{}, SignOffs: map[string]string{}}
	for _, e := range events {
		if err := r.Check(e); err != nil {
			return Review{}, fmt.Errorf("event %d (%s by %s) breaks the review rules: %w", e.Seq, e.Action, e.Actor, err)
		}
		r.apply(e)
	}
	return r, nil
}

func (r Review) Finding(id string) *Finding {
	for _, f := range r.Findings {
		if f.ID == id {
			return f
		}
	}
	return nil
}

func (r Review) Check(e store.Event) error {
	if !r.started {
		if e.Action != Started {
			return errors.New("the review has not started")
		}
		if e.Actor != Tool {
			return fmt.Errorf("only %s starts a review", Tool)
		}
		var p StartedPayload
		if err := decode(e, &p); err != nil {
			return err
		}
		if p.Snapshot == "" {
			return errors.New("a review needs a snapshot")
		}
		return nil
	}
	if r.Decision != nil && r.Decision.Snapshot == r.Snapshot && r.Decision.Outcome != Accept {
		return fmt.Errorf("the review is %s", r.terminal())
	}
	switch e.Action {
	case Started:
		return errors.New("the review has already started")
	case Verified:
		var p VerifiedPayload
		if err := r.by(e, &p, Tool); err != nil {
			return err
		}
		return r.current(p.Snapshot)
	case Evidenced:
		var p Evidence
		if err := r.by(e, &p, Tool); err != nil {
			return err
		}
		if p.ID == "" || p.Kind == "" {
			return errors.New("evidence needs an id and a kind")
		}
		if _, ok := r.Evidence[p.ID]; ok {
			return fmt.Errorf("evidence %s already exists", p.ID)
		}
		return r.current(p.Snapshot)
	case Submitted:
		var p Finding
		if err := r.by(e, &p, agents...); err != nil {
			return err
		}
		if err := r.current(p.Snapshot); err != nil {
			return err
		}
		if p.ID == "" || p.Claim == "" || p.Trigger == "" || p.Impact == "" || p.Location.File == "" {
			return errors.New("a finding needs an id, a claim, a trigger, an impact and a file")
		}
		if r.Finding(p.ID) != nil {
			return fmt.Errorf("finding %s already exists", p.ID)
		}
		if p.Reproduced {
			return r.proven(p.Evidence)
		}
		return nil
	case Discovered:
		var p DiscoveryPayload
		if err := r.by(e, &p, agents...); err != nil {
			return err
		}
		if err := r.current(p.Snapshot); err != nil {
			return err
		}
		if p.Run.Model == "" || p.Run.Prompt == "" || p.Run.Schema == "" {
			return errors.New("a discovery needs the model, the prompt hash and the schema version")
		}
		if r.Discoveries[e.Actor].Snapshot == r.Snapshot {
			return fmt.Errorf("%s already ran discover on %s", e.Actor, r.Snapshot)
		}
		for _, id := range p.Findings {
			f := r.Finding(id)
			if f == nil || f.Author != e.Actor || f.Snapshot != r.Snapshot {
				return fmt.Errorf("finding %s is not a finding of %s on %s", id, e.Actor, r.Snapshot)
			}
		}
		return nil
	case Assessed:
		var p Assessment
		if err := r.by(e, &p, agents...); err != nil {
			return err
		}
		if err := r.current(p.Snapshot); err != nil {
			return err
		}
		f := r.Finding(p.Finding)
		if f == nil {
			return fmt.Errorf("finding %s does not exist", p.Finding)
		}
		if e.Actor == AgentB && f.Author == AgentA && r.Discoveries[AgentB].Snapshot != r.Snapshot {
			return fmt.Errorf("%s must run discover on %s before it assesses the findings of %s", AgentB, r.Snapshot, AgentA)
		}
		if !slices.Contains([]Stance{Confirmed, Disputes, NeedsEvidence}, p.Stance) {
			return fmt.Errorf("stance %q is not known", p.Stance)
		}
		return nil
	case Disposed:
		var p DispositionPayload
		if err := r.by(e, &p, AgentA, AgentB, Human); err != nil {
			return err
		}
		if r.Finding(p.Finding) == nil {
			return fmt.Errorf("finding %s does not exist", p.Finding)
		}
		if e.Actor == Human {
			if !slices.Contains([]Disposition{Open, Fixed, Dismissed, AcceptedRisk, Obsolete}, p.Disposition) {
				return fmt.Errorf("disposition %q is not known", p.Disposition)
			}
			if p.Reason == "" {
				return errors.New("a human disposition needs a reason")
			}
			return nil
		}
		if p.Disposition != Fixed && p.Disposition != Obsolete {
			return fmt.Errorf("only the human can set a finding to %s", p.Disposition)
		}
		return r.proven(p.Evidence)
	case SignedOff:
		var p SignOffPayload
		if err := r.by(e, &p, agents...); err != nil {
			return err
		}
		if err := r.current(p.Snapshot); err != nil {
			return err
		}
		for _, f := range r.Findings {
			if f.Disposition == Open {
				return fmt.Errorf("finding %s is still open", f.ID)
			}
		}
		return nil
	case Exhausted:
		var p ExhaustedPayload
		return r.by(e, &p, Tool)
	case Replaced:
		var p ReplacedPayload
		if err := r.by(e, &p, Tool); err != nil {
			return err
		}
		if p.Snapshot == "" || p.Snapshot == r.Snapshot {
			return errors.New("a replacement needs a new snapshot")
		}
		return nil
	case Decided:
		var p DecisionPayload
		if err := r.by(e, &p, Human); err != nil {
			return err
		}
		if err := r.current(p.Snapshot); err != nil {
			return err
		}
		switch p.Outcome {
		case Accept:
			if gaps := r.gaps(); len(gaps) > 0 && p.Reason == "" {
				return fmt.Errorf("an acceptance over open gaps needs a reason: %v", gaps)
			}
		case Reject:
			if p.Reason == "" && len(p.Comments) == 0 {
				return errors.New("a reject needs a reason or a line comment")
			}
		case Cancel:
			if p.Reason == "" {
				return fmt.Errorf("a %s needs a reason", p.Outcome)
			}
		default:
			return fmt.Errorf("outcome %q is not known", p.Outcome)
		}
		if len(p.Comments) > 0 && p.Outcome != Reject {
			return errors.New("only a reject carries line comments")
		}
		for _, c := range p.Comments {
			if c.File == "" || c.Line < 1 || strings.TrimSpace(c.Text) == "" {
				return errors.New("a line comment needs a file, a line and a text")
			}
		}
		return nil
	}
	return fmt.Errorf("action %q is not known", e.Action)
}

func (r *Review) apply(e store.Event) {
	r.Revision = e.Seq
	switch e.Action {
	case Started:
		decode(e, &r.Start)
		r.Snapshot, r.started = r.Start.Snapshot, true
	case Verified:
		var p VerifiedPayload
		decode(e, &p)
		r.Verification = &p
	case Evidenced:
		var p Evidence
		decode(e, &p)
		r.Evidence[p.ID] = p
	case Submitted:
		var p Finding
		decode(e, &p)
		p.Author, p.Disposition, p.Stances = e.Actor, Open, map[string]Stance{e.Actor: Confirmed}
		r.Findings = append(r.Findings, &p)
	case Discovered:
		var p DiscoveryPayload
		decode(e, &p)
		r.Discoveries[e.Actor] = p
	case Assessed:
		var p Assessment
		decode(e, &p)
		r.Finding(p.Finding).Stances[e.Actor] = p.Stance
	case Disposed:
		var p DispositionPayload
		decode(e, &p)
		r.Finding(p.Finding).Disposition = p.Disposition
	case SignedOff:
		var p SignOffPayload
		decode(e, &p)
		r.SignOffs[e.Actor] = p.Snapshot
	case Exhausted:
		r.Exhausted = true
	case Replaced:
		var p ReplacedPayload
		decode(e, &p)
		r.Snapshot, r.Verification, r.Decision = p.Snapshot, nil, nil
	case Decided:
		var p DecisionPayload
		decode(e, &p)
		r.Decision = &p
	}
}

func (r Review) Status(live string) (Status, []string) {
	gaps := r.gaps()
	if r.Decision != nil && r.Decision.Outcome != Accept {
		return r.terminal(), r.Decision.reasons()
	}
	if live != r.Snapshot {
		return Stale, []string{fmt.Sprintf("the code is now %s, the review is on %s", live, r.Snapshot)}
	}
	if r.Decision != nil {
		if len(gaps) == 0 {
			return AcceptedConsensus, nil
		}
		return AcceptedOverride, append(gaps, "override reason: "+r.Decision.Reason)
	}
	checks := r.checkGaps()
	switch {
	case len(checks) > 0:
		return Incomplete, gaps
	case r.Exhausted:
		return NeedsHuman, gaps
	case r.disputed():
		return Disputed, gaps
	case len(gaps) == 0:
		return AwaitingHuman, nil
	}
	return InReview, gaps
}

func (d DecisionPayload) reasons() []string {
	var out []string
	if d.Reason != "" {
		out = append(out, d.Reason)
	}
	switch n := len(d.Comments); {
	case n == 1:
		out = append(out, "1 line comment from the human")
	case n > 1:
		out = append(out, fmt.Sprintf("%d line comments from the human", n))
	}
	return out
}

func (r Review) terminal() Status {
	if r.Decision.Outcome == Reject {
		return Rejected
	}
	return Cancelled
}

func (r Review) checkGaps() []string {
	if r.Verification == nil {
		return []string{"no verification run on " + r.Snapshot}
	}
	var gaps []string
	for _, name := range r.Verification.Required {
		if state := r.Verification.Checks[name]; state != "pass" {
			if state == "" {
				state = "missing"
			}
			gaps = append(gaps, fmt.Sprintf("required check %s is %s", name, state))
		}
	}
	return gaps
}

func (r Review) gaps() []string {
	gaps := r.checkGaps()
	for _, f := range r.Findings {
		switch {
		case f.Disposition != Open:
		case disputed(f):
			gaps = append(gaps, fmt.Sprintf("finding %s is disputed", f.ID))
		default:
			gaps = append(gaps, fmt.Sprintf("finding %s is open", f.ID))
		}
	}
	for _, a := range agents {
		if r.SignOffs[a] != r.Snapshot {
			gaps = append(gaps, a+" has not signed off on "+r.Snapshot)
		}
	}
	return gaps
}

func (r Review) disputed() bool {
	return slices.ContainsFunc(r.Findings, func(f *Finding) bool { return f.Disposition == Open && disputed(f) })
}

func (f *Finding) State() string {
	if f.Disposition == Open && disputed(f) {
		return string(Disputed)
	}
	return string(f.Disposition)
}

func disputed(f *Finding) bool {
	for _, s := range f.Stances {
		if s != Confirmed {
			return true
		}
	}
	return false
}

func (r Review) current(snapshot string) error {
	if snapshot != r.Snapshot {
		return fmt.Errorf("snapshot %s is not the current snapshot %s", snapshot, r.Snapshot)
	}
	return nil
}

func (r Review) proven(ids []string) error {
	if len(ids) == 0 {
		return errors.New("this needs evidence recorded on the current snapshot")
	}
	for _, id := range ids {
		ev, ok := r.Evidence[id]
		if !ok {
			return fmt.Errorf("evidence %s does not exist", id)
		}
		if ev.Snapshot != r.Snapshot {
			return fmt.Errorf("evidence %s is from snapshot %s, not the current snapshot %s", id, ev.Snapshot, r.Snapshot)
		}
	}
	return nil
}

func (r Review) by(e store.Event, payload any, actors ...string) error {
	if !slices.Contains(actors, e.Actor) {
		return fmt.Errorf("%s cannot record %s", e.Actor, e.Action)
	}
	return decode(e, payload)
}

func decode(e store.Event, payload any) error {
	if err := json.Unmarshal(e.Payload, payload); err != nil {
		return fmt.Errorf("the %s payload is not valid: %w", e.Action, err)
	}
	return nil
}
