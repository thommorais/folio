package workspace

import (
	"encoding/json"
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"

	"go.yaml.in/yaml/v3"
)

var manifests = []string{"package.json", "go.mod", "Makefile", "justfile"}

var goReplace = regexp.MustCompile(`=>\s*(\.\.?/\S+)`)

type member struct {
	dir  string
	name string
	deps []string
}

type Workspace struct {
	root    string
	members []member
}

func Load(root string) (Workspace, error) {
	patterns, err := patternsOf(root)
	if err != nil {
		return Workspace{}, err
	}
	var include, exclude []string
	for _, p := range patterns {
		if rest, ok := strings.CutPrefix(p, "!"); ok {
			exclude = append(exclude, strings.TrimSuffix(rest, "/"))
		} else {
			include = append(include, strings.TrimSuffix(p, "/"))
		}
	}
	seen := map[string]bool{}
	ws := Workspace{root: root}
	for _, p := range include {
		for _, dir := range expand(root, p) {
			if seen[dir] || excluded(dir, exclude) || !exists(filepath.Join(root, dir, "package.json")) {
				continue
			}
			seen[dir] = true
			ws.members = append(ws.members, read(root, dir))
		}
	}
	slices.SortFunc(ws.members, func(a, b member) int { return strings.Compare(a.dir, b.dir) })
	byName := map[string]string{}
	for _, m := range ws.members {
		if m.name != "" {
			byName[m.name] = m.dir
		}
	}
	for i, m := range ws.members {
		var deps []string
		for _, d := range m.deps {
			if dir, ok := byName[d]; ok {
				deps = append(deps, dir)
			} else if seen[d] {
				deps = append(deps, d)
			}
		}
		ws.members[i].deps = deps
	}
	return ws, nil
}

func (w Workspace) Dirs() []string {
	dirs := make([]string, len(w.members))
	for i, m := range w.members {
		dirs[i] = m.dir
	}
	return dirs
}

func (w Workspace) Select(changed []string) []string {
	picked := map[string]bool{}
	for _, f := range changed {
		if dir := w.Owner(filepath.ToSlash(f)); dir != "" {
			picked[dir] = true
		}
	}
	for grew := true; grew; {
		grew = false
		for _, m := range w.members {
			if picked[m.dir] {
				continue
			}
			for _, d := range m.deps {
				if picked[d] {
					picked[m.dir], grew = true, true
					break
				}
			}
		}
	}
	out := make([]string, 0, len(picked))
	for dir := range picked {
		out = append(out, dir)
	}
	slices.Sort(out)
	return out
}

func (w Workspace) Owner(file string) string {
	best := ""
	for _, m := range w.members {
		if strings.HasPrefix(file, m.dir+"/") && len(m.dir) > len(best) {
			best = m.dir
		}
	}
	if best != "" {
		return best
	}
	for dir := filepath.ToSlash(filepath.Dir(file)); dir != "." && dir != "/"; dir = filepath.ToSlash(filepath.Dir(dir)) {
		for _, name := range manifests {
			if exists(filepath.Join(w.root, dir, name)) {
				return dir
			}
		}
	}
	return ""
}

func patternsOf(root string) ([]string, error) {
	raw, err := os.ReadFile(filepath.Join(root, "pnpm-workspace.yaml"))
	if err == nil {
		var cfg struct {
			Packages []string `yaml:"packages"`
		}
		if err := yaml.Unmarshal(raw, &cfg); err != nil {
			return nil, err
		}
		return cfg.Packages, nil
	}
	if !errors.Is(err, os.ErrNotExist) {
		return nil, err
	}
	raw, err = os.ReadFile(filepath.Join(root, "package.json"))
	if errors.Is(err, os.ErrNotExist) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	var pkg struct {
		Workspaces json.RawMessage `json:"workspaces"`
	}
	if err := json.Unmarshal(raw, &pkg); err != nil || len(pkg.Workspaces) == 0 {
		return nil, nil
	}
	var list []string
	if json.Unmarshal(pkg.Workspaces, &list) == nil {
		return list, nil
	}
	var obj struct {
		Packages []string `json:"packages"`
	}
	_ = json.Unmarshal(pkg.Workspaces, &obj)
	return obj.Packages, nil
}

func expand(root, pattern string) []string {
	var out []string
	if prefix, ok := strings.CutSuffix(pattern, "/**"); ok {
		base := filepath.Join(root, prefix)
		_ = filepath.WalkDir(base, func(path string, d fs.DirEntry, err error) error {
			if err != nil || !d.IsDir() {
				return nil
			}
			if d.Name() == "node_modules" || strings.HasPrefix(d.Name(), ".") && path != base {
				return filepath.SkipDir
			}
			if rel, err := filepath.Rel(root, path); err == nil {
				out = append(out, filepath.ToSlash(rel))
			}
			return nil
		})
		return out
	}
	matches, _ := filepath.Glob(filepath.Join(root, pattern))
	for _, m := range matches {
		if info, err := os.Stat(m); err == nil && info.IsDir() {
			if rel, err := filepath.Rel(root, m); err == nil {
				out = append(out, filepath.ToSlash(rel))
			}
		}
	}
	return out
}

func excluded(dir string, patterns []string) bool {
	for _, p := range patterns {
		if ok, _ := filepath.Match(p, dir); ok {
			return true
		}
	}
	return false
}

func read(root, dir string) member {
	m := member{dir: dir}
	if raw, err := os.ReadFile(filepath.Join(root, dir, "package.json")); err == nil {
		var pkg struct {
			Name                 string            `json:"name"`
			Dependencies         map[string]string `json:"dependencies"`
			DevDependencies      map[string]string `json:"devDependencies"`
			PeerDependencies     map[string]string `json:"peerDependencies"`
			OptionalDependencies map[string]string `json:"optionalDependencies"`
		}
		if json.Unmarshal(raw, &pkg) == nil {
			m.name = pkg.Name
			for _, deps := range []map[string]string{pkg.Dependencies, pkg.DevDependencies, pkg.PeerDependencies, pkg.OptionalDependencies} {
				for name := range deps {
					m.deps = append(m.deps, name)
				}
			}
		}
	}
	if raw, err := os.ReadFile(filepath.Join(root, dir, "go.mod")); err == nil {
		for _, match := range goReplace.FindAllStringSubmatch(string(raw), -1) {
			target := filepath.ToSlash(filepath.Clean(filepath.Join(dir, match[1])))
			m.deps = append(m.deps, target)
		}
	}
	slices.Sort(m.deps)
	return m
}

func exists(path string) bool {
	_, err := os.Stat(path)
	return err == nil
}
