package main

import (
	"errors"
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
	"text/tabwriter"

	"github.com/spf13/cobra"

	"folio/cli/internal/client"
)

const decisionPageSize = 500

var decisionRefPattern = regexp.MustCompile(`^(?i:adr-)?0*([1-9][0-9]*)$`)

func parseDecisionRef(ref string) (int, error) {
	match := decisionRefPattern.FindStringSubmatch(strings.TrimSpace(ref))
	if match == nil {
		return 0, fmt.Errorf("%q is not a decision: use ADR-0003, adr-3 or 3", ref)
	}
	return strconv.Atoi(match[1])
}

func adrCommand() *cobra.Command {
	cmd := &cobra.Command{
		Use:     "adr",
		Short:   "Read and decide architecture decision records (ADRs)",
		Aliases: []string{"adrs", "decision", "decisions"},
		Long: `Read and decide architecture decision records (ADRs).

An ADR starts as proposed when a grilling interview finishes with a question
marked durable. Revise it while it is proposed. Only its creator accepts,
rejects or deprecates it. An accepted ADR cannot change: supersede it, revise
the new proposal, and accept that. Every command takes ADR-0003, adr-3 or 3.`,
	}
	cmd.PersistentFlags().StringVarP(&flagProject, "project", "p", "", "project id or client/domain/slug")
	cmd.AddCommand(adrListCommand(), adrShowCommand(), adrHistoryCommand(), adrReviseCommand(),
		adrStatusCommand("accept", "accepted", "Accept a proposed ADR; a replacement also supersedes the ADR it replaces"),
		adrStatusCommand("reject", "rejected", "Reject a proposed ADR"),
		adrStatusCommand("deprecate", "deprecated", "Deprecate an accepted ADR that no longer applies"),
		adrSupersedeCommand(), adrExportCommand())
	return cmd
}

type adrTarget struct {
	folio   *client.Client
	project string
	number  int
}

func resolveADR(ref string) (adrTarget, error) {
	number, err := parseDecisionRef(ref)
	if err != nil {
		return adrTarget{}, err
	}
	project, err := resolveProject()
	if err != nil {
		return adrTarget{}, err
	}
	folio, err := api()
	if err != nil {
		return adrTarget{}, err
	}
	return adrTarget{folio: folio, project: project, number: number}, nil
}

func adrListCommand() *cobra.Command {
	var filter client.DecisionFilter
	cmd := &cobra.Command{
		Use:   "list",
		Short: "List the project's ADRs by number",
		Args:  cobra.NoArgs,
		RunE: func(_ *cobra.Command, _ []string) error {
			project, err := resolveProject()
			if err != nil {
				return err
			}
			folio, err := api()
			if err != nil {
				return err
			}
			list, err := folio.ListDecisions(project, filter)
			if err != nil {
				return err
			}
			noteIfPaged(len(list), filter.Limit)
			return renderDecisions(list)
		},
	}
	cmd.Flags().StringVar(&filter.Status, "status", "", "proposed, accepted, rejected, deprecated or superseded")
	cmd.Flags().StringVarP(&filter.Search, "query", "q", "", "match the title")
	cmd.Flags().IntVar(&filter.Limit, "limit", 0, "maximum rows")
	cmd.Flags().IntVar(&filter.Offset, "offset", 0, "rows to skip")
	return cmd
}

func renderDecisions(list []client.Decision) error {
	if flagJSON {
		return encode(list)
	}
	if len(list) == 0 {
		fmt.Println("no decisions")
		return nil
	}
	out := tabwriter.NewWriter(os.Stdout, 0, 8, 2, ' ', 0)
	fmt.Fprintln(out, "REF\tSTATUS\tTITLE")
	for _, d := range list {
		fmt.Fprintf(out, "%s\t%s\t%s\n", d.Ref, d.Status, d.Content.Title)
	}
	return out.Flush()
}

func adrShowCommand() *cobra.Command {
	return &cobra.Command{
		Use:   "show <adr>",
		Short: "Print one ADR as MADR markdown",
		Args:  cobra.ExactArgs(1),
		RunE: func(_ *cobra.Command, args []string) error {
			target, err := resolveADR(args[0])
			if err != nil {
				return err
			}
			d, err := target.folio.GetDecision(target.project, target.number)
			if err != nil {
				return err
			}
			if flagJSON {
				return encode(d)
			}
			var refs map[string]int
			if d.Supersedes != "" || d.SupersededBy != "" {
				list, err := allDecisions(target.folio, target.project)
				if err != nil {
					return err
				}
				refs = numbersByID(list)
			}
			fmt.Print(renderMADR(d, refs))
			return nil
		},
	}
}

func adrHistoryCommand() *cobra.Command {
	return &cobra.Command{
		Use:   "history <adr>",
		Short: "List every version of an ADR, oldest first",
		Args:  cobra.ExactArgs(1),
		RunE: func(_ *cobra.Command, args []string) error {
			target, err := resolveADR(args[0])
			if err != nil {
				return err
			}
			versions, err := target.folio.DecisionVersions(target.project, target.number)
			if err != nil {
				return err
			}
			if flagJSON {
				return encode(versions)
			}
			names := map[string]string{}
			if project, err := target.folio.GetProject(target.project); err == nil {
				names = memberNames(project.Members)
			}
			out := tabwriter.NewWriter(os.Stdout, 0, 8, 2, ' ', 0)
			fmt.Fprintln(out, "VERSION\tSTATUS\tAUTHOR\tAT\tTITLE")
			for _, v := range versions {
				author := v.Author
				if name, ok := names[v.Author]; ok {
					author = name
				}
				fmt.Fprintf(out, "%d\t%s\t%s\t%s\t%s\n", v.Version, v.Status, author, v.At, v.Content.Title)
			}
			return out.Flush()
		},
	}
}

func memberNames(members []client.Member) map[string]string {
	names := make(map[string]string, len(members))
	for _, m := range members {
		switch {
		case m.Name != "":
			names[m.UserID] = m.Name
		case m.Email != "":
			names[m.UserID] = m.Email
		}
	}
	return names
}

type reviseFlags struct {
	title, context, outcome, why, chosen string
	drivers, good, bad, links            []string
}

var reviseFieldFlags = []string{"title", "context", "outcome", "why", "chosen", "driver", "good", "bad", "link"}

func anyFieldFlag(cmd *cobra.Command) bool {
	for _, name := range reviseFieldFlags {
		if cmd.Flags().Changed(name) {
			return true
		}
	}
	return false
}

func (f reviseFlags) apply(cmd *cobra.Command, c *client.DecisionContent) error {
	text := map[string]struct {
		value  string
		target *string
	}{
		"title": {f.title, &c.Title}, "outcome": {f.outcome, &c.Outcome}, "why": {f.why, &c.Why},
	}
	for name, field := range text {
		if cmd.Flags().Changed(name) {
			*field.target = field.value
		}
	}
	if cmd.Flags().Changed("context") {
		body, err := bodyFrom(f.context)
		if err != nil {
			return err
		}
		c.Context = body
	}
	lists := map[string]struct {
		value  []string
		target *[]string
	}{
		"driver": {f.drivers, &c.Drivers}, "good": {f.good, &c.Positive}, "bad": {f.bad, &c.Negative}, "link": {f.links, &c.Links},
	}
	for name, field := range lists {
		if cmd.Flags().Changed(name) {
			*field.target = field.value
		}
	}
	if cmd.Flags().Changed("chosen") {
		c.Chosen = f.chosen
		if !cmd.Flags().Changed("outcome") {
			for _, o := range c.Options {
				if o.Key == f.chosen {
					c.Outcome = o.Text
				}
			}
		}
	}
	return nil
}

func adrReviseCommand() *cobra.Command {
	var flags reviseFlags
	cmd := &cobra.Command{
		Use:   "revise <adr>",
		Short: "Change a proposed ADR; each flag replaces that field, the rest stays",
		Long: `Change a proposed ADR. Each flag replaces that field and the rest stays.
A list flag replaces the whole list: repeat it for each item. --context -
reads the context from stdin. --chosen also sets the outcome to that option's
text unless --outcome is given.`,
		Args: cobra.ExactArgs(1),
		RunE: func(cmd *cobra.Command, args []string) error {
			if !anyFieldFlag(cmd) {
				return errors.New("nothing to change: give at least one field flag")
			}
			target, err := resolveADR(args[0])
			if err != nil {
				return err
			}
			d, err := target.folio.GetDecision(target.project, target.number)
			if err != nil {
				return err
			}
			content := d.Content
			if err := flags.apply(cmd, &content); err != nil {
				return err
			}
			revised, err := target.folio.ReviseDecision(target.project, target.number, content)
			if err != nil {
				return err
			}
			return renderDecisionLine(revised)
		},
	}
	cmd.Flags().StringVar(&flags.title, "title", "", "title")
	cmd.Flags().StringVar(&flags.context, "context", "", "context and problem statement, or - for stdin")
	cmd.Flags().StringVar(&flags.outcome, "outcome", "", "decision outcome")
	cmd.Flags().StringVar(&flags.why, "why", "", "the reason for the chosen option")
	cmd.Flags().StringVar(&flags.chosen, "chosen", "", "key of the chosen option, a to d")
	cmd.Flags().StringArrayVar(&flags.drivers, "driver", nil, "decision driver, repeat for each")
	cmd.Flags().StringArrayVar(&flags.good, "good", nil, "positive consequence, repeat for each")
	cmd.Flags().StringArrayVar(&flags.bad, "bad", nil, "negative consequence, repeat for each")
	cmd.Flags().StringArrayVar(&flags.links, "link", nil, "link, repeat for each")
	return cmd
}

func renderDecisionLine(d client.Decision) error {
	if flagJSON {
		return encode(d)
	}
	fmt.Printf("%s %s v%d: %s\n", d.Ref, d.Status, d.Version, d.Content.Title)
	return nil
}

func adrStatusCommand(verb, status, short string) *cobra.Command {
	return &cobra.Command{
		Use:   verb + " <adr>",
		Short: short,
		Args:  cobra.ExactArgs(1),
		RunE: func(_ *cobra.Command, args []string) error {
			target, err := resolveADR(args[0])
			if err != nil {
				return err
			}
			d, err := target.folio.SetDecisionStatus(target.project, target.number, status)
			if err != nil {
				return err
			}
			return renderDecisionLine(d)
		},
	}
}

func adrSupersedeCommand() *cobra.Command {
	return &cobra.Command{
		Use:   "supersede <adr>",
		Short: "Propose a replacement for an accepted ADR, copied from it",
		Long: `Propose a replacement for an accepted ADR. The new ADR starts as a copy and
you are its creator. Revise it, then accept it: that marks the old ADR as
superseded.`,
		Args: cobra.ExactArgs(1),
		RunE: func(_ *cobra.Command, args []string) error {
			target, err := resolveADR(args[0])
			if err != nil {
				return err
			}
			d, err := target.folio.SupersedeDecision(target.project, target.number)
			if err != nil {
				return err
			}
			return renderDecisionLine(d)
		},
	}
}

func madrDate(d client.Decision) string {
	date := d.DecidedAt
	if date == "" {
		date = d.CreatedAt
	}
	if len(date) >= 10 {
		return date[:10]
	}
	return date
}

func madrRef(refs map[string]int, id string) (string, bool) {
	n, ok := refs[id]
	if !ok {
		return "", false
	}
	return fmt.Sprintf("ADR-%04d", n), true
}

func madrList(b *strings.Builder, heading string, items []string, prefix string) {
	if len(items) == 0 {
		return
	}
	fmt.Fprintf(b, "\n%s\n\n", heading)
	for _, item := range items {
		fmt.Fprintf(b, "- %s%s\n", prefix, item)
	}
}

func renderMADR(d client.Decision, refs map[string]int) string {
	c := d.Content
	var b strings.Builder
	fmt.Fprintf(&b, "# %s\n\n", c.Title)

	fmt.Fprintf(&b, "- Status: %s\n- Date: %s\n", madrStatus(d, refs), madrDate(d))

	if strings.TrimSpace(c.Context) != "" {
		fmt.Fprintf(&b, "\n## Context and Problem Statement\n\n%s\n", strings.TrimSpace(c.Context))
	}
	madrList(&b, "## Decision Drivers", c.Drivers, "")

	options := make([]string, 0, len(c.Options))
	for _, o := range c.Options {
		options = append(options, o.Text)
	}
	madrList(&b, "## Considered Options", options, "")

	b.WriteString("\n## Decision Outcome\n\n")
	why := strings.TrimRight(strings.TrimSpace(c.Why), ".")
	switch {
	case c.Chosen != "" && why != "":
		fmt.Fprintf(&b, "Chosen option: %q, because %s.\n", c.Outcome, why)
	case c.Chosen != "":
		fmt.Fprintf(&b, "Chosen option: %q.\n", c.Outcome)
	case why != "":
		fmt.Fprintf(&b, "%s\n\n%s.\n", strings.TrimSpace(c.Outcome), why)
	default:
		fmt.Fprintf(&b, "%s\n", strings.TrimSpace(c.Outcome))
	}
	madrList(&b, "### Positive Consequences", c.Positive, "")
	madrList(&b, "### Negative Consequences", c.Negative, "")

	var pros strings.Builder
	for _, o := range c.Options {
		if len(o.Pros) == 0 && len(o.Cons) == 0 {
			continue
		}
		fmt.Fprintf(&pros, "\n### %s\n\n", o.Text)
		for _, p := range o.Pros {
			fmt.Fprintf(&pros, "- Good, because %s\n", p)
		}
		for _, con := range o.Cons {
			fmt.Fprintf(&pros, "- Bad, because %s\n", con)
		}
	}
	if pros.Len() > 0 {
		b.WriteString("\n## Pros and Cons of the Options\n")
		b.WriteString(pros.String())
	}

	var links []string
	if ref, ok := madrRef(refs, d.Supersedes); ok {
		links = append(links, "Supersedes "+ref)
	}
	links = append(links, c.Links...)
	madrList(&b, "## Links", links, "")
	return b.String()
}
