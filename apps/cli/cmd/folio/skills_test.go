package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"

	"github.com/spf13/cobra"

	"folio/cli/guide"
)

func runOut(t *testing.T, cmd *cobra.Command, args ...string) (string, error) {
	t.Helper()
	var out bytes.Buffer
	cmd.SetOut(&out)
	cmd.SetErr(&out)
	cmd.SetArgs(args)
	err := cmd.Execute()
	return out.String(), err
}

func TestSkillsGetPrintsTheMainGuide(t *testing.T) {
	out, err := runOut(t, skillsCommand(), "get")
	if err != nil {
		t.Fatal(err)
	}
	want, _ := guide.Get("")
	if out != want {
		t.Fatalf("want the main guide, got %q", heading(out))
	}
}

func TestSkillsGetPrintsOneReference(t *testing.T) {
	out, err := runOut(t, skillsCommand(), "get", "--reference", "adrs")
	if err != nil {
		t.Fatal(err)
	}
	if heading(out) != "# folio ADRs" {
		t.Fatalf("want the ADR reference, got %q", heading(out))
	}
}

func TestSkillsGetRefusesAnUnknownReference(t *testing.T) {
	_, err := runOut(t, skillsCommand(), "get", "--reference", "nope")
	if err == nil || !strings.Contains(err.Error(), "wayfinding") {
		t.Fatalf("want an error that names the references, got %v", err)
	}
}

func TestPluginInstallWritesTheSkillAndRegistersIt(t *testing.T) {
	home := t.TempDir()
	t.Setenv("FOLIO_CONFIG_DIR", home)
	claude := t.TempDir()
	t.Setenv("CLAUDE_CONFIG_DIR", claude)

	out, err := runOut(t, pluginCommand(), "install")
	if err != nil {
		t.Fatal(err)
	}

	dest := filepath.Join(home, "plugin")
	skill, err := os.ReadFile(filepath.Join(dest, "skills", "folio-cli", "SKILL.md"))
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(skill), "folio skills get") {
		t.Errorf("SKILL.md does not send the agent to folio skills get:\n%s", skill)
	}
	if _, err := os.Stat(filepath.Join(dest, ".claude-plugin", "plugin.json")); err != nil {
		t.Errorf("plugin.json: %v", err)
	}

	raw, err := os.ReadFile(filepath.Join(claude, "settings.json"))
	if err != nil {
		t.Fatal(err)
	}
	var settings struct {
		Env map[string]string `json:"env"`
	}
	if err := json.Unmarshal(raw, &settings); err != nil {
		t.Fatal(err)
	}
	if settings.Env["CLAUDE_CODE_PLUGIN_DIRS"] != dest {
		t.Errorf("CLAUDE_CODE_PLUGIN_DIRS = %q, want %q", settings.Env["CLAUDE_CODE_PLUGIN_DIRS"], dest)
	}
	if !strings.Contains(out, dest) {
		t.Errorf("output does not name %s:\n%s", dest, out)
	}
}

var (
	fence      = regexp.MustCompile("(?s)```[a-z]*\n(.*?)```")
	inlineCode = regexp.MustCompile("`([^`\n]+)`")
	invocation = regexp.MustCompile(`(?:^|[\s(])folio ([^|;#)]*)`)
	commandArg = regexp.MustCompile(`^[a-z][a-z-]*$`)
)

func TestEveryCommandAndFlagInTheGuideExists(t *testing.T) {
	root := rootCommand()
	for _, name := range append([]string{""}, guide.References()...) {
		text, _ := guide.Get(name)
		for _, call := range invocations(text) {
			tokens := strings.Fields(call)
			var words []string
			for _, tok := range tokens {
				if !commandArg.MatchString(tok) {
					break
				}
				words = append(words, tok)
			}
			if len(tokens) > 0 && strings.HasPrefix(tokens[0], "<") {
				continue
			}
			cmd, rest, err := root.Find(words)
			if err == nil && cmd.HasSubCommands() && len(rest) > 0 {
				err = fmt.Errorf("%s has no subcommand %q", cmd.CommandPath(), rest[0])
			}
			if err != nil {
				t.Errorf("%s: `folio %s`: %v", reference(name), call, err)
				continue
			}
			for _, tok := range tokens {
				flag := strings.Trim(tok, "[]")
				if !strings.HasPrefix(flag, "-") || flag == "-" {
					continue
				}
				flag, _, _ = strings.Cut(flag, "=")
				if !hasFlag(cmd, flag) {
					t.Errorf("%s: `folio %s`: %s has no flag %s", reference(name), call, cmd.CommandPath(), flag)
				}
			}
		}
	}
}

func invocations(text string) []string {
	var calls []string
	for _, block := range fence.FindAllStringSubmatch(text, -1) {
		for _, line := range strings.Split(block[1], "\n") {
			for _, m := range invocation.FindAllStringSubmatch(line, -1) {
				calls = append(calls, m[1])
			}
		}
	}
	for _, span := range inlineCode.FindAllStringSubmatch(fence.ReplaceAllString(text, ""), -1) {
		if strings.HasPrefix(span[1], "folio ") {
			calls = append(calls, strings.TrimPrefix(span[1], "folio "))
		}
	}
	return calls
}

func hasFlag(cmd *cobra.Command, flag string) bool {
	if long, ok := strings.CutPrefix(flag, "--"); ok {
		return cmd.Flags().Lookup(long) != nil || cmd.InheritedFlags().Lookup(long) != nil || long == "help"
	}
	short := strings.TrimPrefix(flag, "-")
	return cmd.Flags().ShorthandLookup(short) != nil || cmd.InheritedFlags().ShorthandLookup(short) != nil
}

func reference(name string) string {
	if name == "" {
		return "guide"
	}
	return name
}

func heading(text string) string {
	line, _, _ := strings.Cut(text, "\n")
	return line
}
