package main

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strconv"
	"strings"

	"github.com/spf13/cobra"

	"folio/cli/internal/client"
	"folio/cli/internal/git"
)

const (
	indexName   = "README.md"
	indexMarker = "<!-- written by folio adr export; it is rewritten on each export -->"
)

var adrFilePattern = regexp.MustCompile(`^([0-9]{4,})-.+\.md$`)

func adrFileName(d client.Decision) string {
	return fmt.Sprintf("%04d-%s.md", d.Number, d.Slug)
}

func allDecisions(folio *client.Client, project string) ([]client.Decision, error) {
	var out []client.Decision
	for offset := 0; ; offset += decisionPageSize {
		page, err := folio.ListDecisions(project, client.DecisionFilter{Limit: decisionPageSize, Offset: offset})
		if err != nil {
			return nil, err
		}
		out = append(out, page...)
		if len(page) < decisionPageSize {
			return out, nil
		}
	}
}

func numbersByID(list []client.Decision) map[string]int {
	refs := make(map[string]int, len(list))
	for _, d := range list {
		refs[d.ID] = d.Number
	}
	return refs
}

func madrStatus(d client.Decision, refs map[string]int) string {
	if ref, ok := madrRef(refs, d.SupersededBy); ok && d.Status == "superseded" {
		return "superseded by " + ref
	}
	return d.Status
}

func exportFiles(list []client.Decision) map[string]string {
	refs := numbersByID(list)
	sorted := append([]client.Decision(nil), list...)
	sort.Slice(sorted, func(a, b int) bool { return sorted[a].Number < sorted[b].Number })

	files := make(map[string]string, len(sorted)+1)
	var index strings.Builder
	index.WriteString(indexMarker + "\n# Architecture decision records\n\n| ADR | Title | Status |\n| --- | --- | --- |\n")
	for _, d := range sorted {
		name := adrFileName(d)
		files[name] = renderMADR(d, refs)
		title := strings.ReplaceAll(d.Content.Title, "|", `\|`)
		fmt.Fprintf(&index, "| [%s](%s) | %s | %s |\n", d.Ref, name, title, madrStatus(d, refs))
	}
	files[indexName] = index.String()
	return files
}

func checkExportDir(dir string, files map[string]string) error {
	entries, err := os.ReadDir(dir)
	if errors.Is(err, os.ErrNotExist) {
		return nil
	}
	if err != nil {
		return err
	}
	ours := map[int]string{}
	for name := range files {
		if match := adrFilePattern.FindStringSubmatch(name); match != nil {
			n, _ := strconv.Atoi(match[1])
			ours[n] = name
		}
	}
	var clashes []string
	for _, entry := range entries {
		name := entry.Name()
		if name == indexName {
			raw, err := os.ReadFile(filepath.Join(dir, name))
			if err != nil {
				return err
			}
			if !strings.HasPrefix(string(raw), indexMarker) {
				clashes = append(clashes, name+" was not written by folio")
			}
			continue
		}
		match := adrFilePattern.FindStringSubmatch(name)
		if match == nil {
			continue
		}
		n, _ := strconv.Atoi(match[1])
		if want, ok := ours[n]; ok && want != name {
			clashes = append(clashes, fmt.Sprintf("%s holds the number of %s", name, want))
		}
	}
	if len(clashes) > 0 {
		sort.Strings(clashes)
		return fmt.Errorf("nothing exported to %s: %s; move these files or pass --dir", dir, strings.Join(clashes, ", "))
	}
	return nil
}

func defaultExportDir(root, cwd string) string {
	if root == "" {
		root = cwd
	}
	return filepath.Join(root, "docs", "adr")
}

func adrExportCommand() *cobra.Command {
	var dir string
	cmd := &cobra.Command{
		Use:   "export",
		Short: "Write every ADR as MADR markdown, with an index, into docs/adr",
		Long: `Write every ADR of the project as NNNN-slug.md, plus a README.md index, into
docs/adr at the root of the current git repository. Outside a repository it
writes to ./docs/adr. Export is optional: folio stays the source of truth, and
each export rewrites the files it owns. It writes nothing when another file
holds an ADR's number or README.md was not written by folio.`,
		Args: cobra.NoArgs,
		RunE: func(cmd *cobra.Command, _ []string) error {
			project, err := resolveProject()
			if err != nil {
				return err
			}
			if !cmd.Flags().Changed("dir") {
				cwd, err := os.Getwd()
				if err != nil {
					return err
				}
				dir = defaultExportDir(git.Root(cwd), cwd)
			}
			folio, err := api()
			if err != nil {
				return err
			}
			list, err := allDecisions(folio, project)
			if err != nil {
				return err
			}
			if len(list) == 0 {
				fmt.Println("no decisions to export")
				return nil
			}
			files := exportFiles(list)
			if err := checkExportDir(dir, files); err != nil {
				return err
			}
			if err := os.MkdirAll(dir, 0o755); err != nil {
				return err
			}
			for name, content := range files {
				if err := os.WriteFile(filepath.Join(dir, name), []byte(content), 0o644); err != nil {
					return err
				}
			}
			fmt.Printf("wrote %d ADRs and %s to %s\n", len(list), indexName, dir)
			return nil
		},
	}
	cmd.Flags().StringVar(&dir, "dir", "", "folder to write into (default docs/adr at the repository root)")
	return cmd
}
