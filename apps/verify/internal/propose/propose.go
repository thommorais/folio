package propose

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"

	"go.yaml.in/yaml/v3"

	"folio/verify/internal/llm"
	"folio/verify/internal/profile"
	"folio/verify/internal/report"
)

const Kind = "proposal"

var shells = []string{"sh", "bash", "zsh", "dash", "fish"}

func Ground(dir string, wanted []string, proposals []llm.Proposal) ([]llm.Proposal, []string) {
	var kept []llm.Proposal
	var notes []string
	drop := func(p llm.Proposal, why string) {
		notes = append(notes, fmt.Sprintf("The %s proposal was dropped: %s.", p.Check, why))
	}
	for _, p := range proposals {
		switch {
		case !slices.Contains(wanted, p.Check):
			drop(p, "folio-verify did not ask for this check")
		case len(p.Run) == 0 || strings.TrimSpace(p.Run[0]) == "":
			drop(p, "it has no command")
		case slices.Contains(shells, filepath.Base(p.Run[0])):
			drop(p, "it runs a shell")
		default:
			var evidence []llm.Evidence
			for _, e := range p.Evidence {
				if grounded(dir, e) {
					evidence = append(evidence, e)
				}
			}
			if len(evidence) == 0 {
				drop(p, "no evidence matches a line in the repository")
				continue
			}
			p.Evidence = evidence
			kept = append(kept, p)
		}
	}
	return kept, notes
}

func grounded(dir string, e llm.Evidence) bool {
	text := strings.TrimSpace(e.Text)
	if text == "" || e.Line < 1 || !filepath.IsLocal(e.File) {
		return false
	}
	raw, err := os.ReadFile(filepath.Join(dir, e.File))
	if err != nil {
		return false
	}
	lines := strings.Split(string(raw), "\n")
	return e.Line <= len(lines) && strings.Contains(lines[e.Line-1], text)
}

func Judgment(p llm.Proposal) report.Judgment {
	doc := document()
	add(checksOf(doc), p)
	snippet, _ := encode(doc)
	refs := make([]string, len(p.Evidence))
	for i, e := range p.Evidence {
		refs[i] = e.File + ":" + strconv.Itoa(e.Line)
	}
	return report.Judgment{
		Kind:     Kind,
		Check:    p.Check,
		Verdict:  p.Reason,
		Lines:    strings.Split(strings.TrimRight(string(snippet), "\n"), "\n"),
		Evidence: strings.Join(refs, ", "),
	}
}

func Write(dir string, proposals []llm.Proposal) ([]string, []string, error) {
	path := filepath.Join(dir, profile.OverrideFile)
	original, err := os.ReadFile(path)
	exists := err == nil
	if err != nil && !errors.Is(err, os.ErrNotExist) {
		return nil, nil, err
	}
	doc := document()
	if exists && len(bytes.TrimSpace(original)) > 0 {
		if err := yaml.Unmarshal(original, doc); err != nil {
			return nil, nil, fmt.Errorf("%s: %w", profile.OverrideFile, err)
		}
	}
	if len(doc.Content) == 0 || doc.Content[0].Kind != yaml.MappingNode {
		return nil, nil, fmt.Errorf("%s: the top level must be a map", profile.OverrideFile)
	}
	checks := checksOf(doc)
	if checks == nil {
		return nil, nil, fmt.Errorf("%s: checks must be a map", profile.OverrideFile)
	}
	var written, notes []string
	for _, p := range proposals {
		if lookup(checks, p.Check) != nil {
			notes = append(notes, fmt.Sprintf("%s already configures %s, so its proposal was not written.", profile.OverrideFile, p.Check))
			continue
		}
		add(checks, p)
		written = append(written, p.Check)
	}
	if len(written) == 0 {
		return nil, notes, nil
	}
	out, err := encode(doc)
	if err != nil {
		return nil, nil, err
	}
	if err := os.WriteFile(path, out, 0o644); err != nil {
		return nil, nil, err
	}
	if _, err := profile.Load(dir); err != nil {
		if exists {
			_ = os.WriteFile(path, original, 0o644)
		} else {
			_ = os.Remove(path)
		}
		return nil, nil, fmt.Errorf("the proposals did not make a valid %s, so it was not changed: %w", profile.OverrideFile, err)
	}
	return written, notes, nil
}

func document() *yaml.Node {
	return &yaml.Node{Kind: yaml.DocumentNode, Content: []*yaml.Node{{Kind: yaml.MappingNode}}}
}

func checksOf(doc *yaml.Node) *yaml.Node {
	root := doc.Content[0]
	if checks := lookup(root, "checks"); checks != nil {
		if checks.Kind == yaml.ScalarNode && checks.Tag == "!!null" {
			checks.Kind, checks.Tag, checks.Value = yaml.MappingNode, "", ""
		}
		if checks.Kind != yaml.MappingNode {
			return nil
		}
		return checks
	}
	checks := &yaml.Node{Kind: yaml.MappingNode}
	root.Content = append([]*yaml.Node{scalar("checks"), checks}, root.Content...)
	return checks
}

func lookup(m *yaml.Node, key string) *yaml.Node {
	for i := 0; i+1 < len(m.Content); i += 2 {
		if m.Content[i].Value == key {
			return m.Content[i+1]
		}
	}
	return nil
}

func add(checks *yaml.Node, p llm.Proposal) {
	run := &yaml.Node{Kind: yaml.SequenceNode, Style: yaml.FlowStyle}
	for _, arg := range p.Run {
		run.Content = append(run.Content, scalar(arg))
	}
	entry := &yaml.Node{Kind: yaml.MappingNode, Content: []*yaml.Node{scalar("run"), run}}
	if p.Paths {
		entry.Content = append(entry.Content, scalar("paths"), &yaml.Node{Kind: yaml.ScalarNode, Tag: "!!bool", Value: "true"})
	}
	checks.Content = append(checks.Content, scalar(p.Check), entry)
}

func scalar(value string) *yaml.Node {
	return &yaml.Node{Kind: yaml.ScalarNode, Tag: "!!str", Value: value}
}

func encode(doc *yaml.Node) ([]byte, error) {
	var b bytes.Buffer
	enc := yaml.NewEncoder(&b)
	enc.SetIndent(2)
	if err := enc.Encode(doc); err != nil {
		return nil, err
	}
	if err := enc.Close(); err != nil {
		return nil, err
	}
	return b.Bytes(), nil
}
