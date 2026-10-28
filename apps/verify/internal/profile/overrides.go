package profile

import (
	"bytes"
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"slices"
	"strings"

	"go.yaml.in/yaml/v3"
)

const OverrideFile = ".verify.yaml"

type UIServer struct {
	DevServer []string `json:"dev_server"`
	URL       string   `json:"url"`
	Source    string   `json:"source"`
	Hash      string   `json:"hash"`
}

type command struct {
	argv  []string
	shell bool
}

func (c *command) UnmarshalYAML(node *yaml.Node) error {
	switch node.Kind {
	case yaml.ScalarNode:
		if strings.TrimSpace(node.Value) != "" {
			c.argv, c.shell = []string{"sh", "-c", node.Value}, true
		}
		return nil
	case yaml.SequenceNode:
		return node.Decode(&c.argv)
	}
	return fmt.Errorf("line %d: run must be a string or a list", node.Line)
}

type overrides struct {
	Checks map[Check]struct {
		Run   command `yaml:"run"`
		Paths bool    `yaml:"paths"`
		Skip  bool    `yaml:"skip"`
	} `yaml:"checks"`
	UI *struct {
		DevServer command `yaml:"dev_server"`
		URL       string  `yaml:"url"`
	} `yaml:"ui"`
}

func Load(dir string) (Profile, error) {
	p := Discover(dir)
	raw, err := os.ReadFile(filepath.Join(dir, OverrideFile))
	if errors.Is(err, os.ErrNotExist) {
		return p, nil
	}
	if err != nil {
		return Profile{}, err
	}
	var o overrides
	dec := yaml.NewDecoder(bytes.NewReader(raw))
	dec.KnownFields(true)
	if err := dec.Decode(&o); err != nil && !errors.Is(err, io.EOF) {
		return Profile{}, fmt.Errorf("%s: %w", OverrideFile, err)
	}
	hash := digest(raw)
	for _, check := range Checks {
		c, ok := o.Checks[check]
		if !ok {
			continue
		}
		if check == UI {
			return Profile{}, fmt.Errorf("%s: configure the UI check under ui:, not checks:", OverrideFile)
		}
		switch {
		case c.Skip && len(c.Run.argv) > 0:
			return Profile{}, fmt.Errorf("%s: %s: use run or skip, not both", OverrideFile, check)
		case !c.Skip && len(c.Run.argv) == 0:
			return Profile{}, fmt.Errorf("%s: %s: needs run or skip", OverrideFile, check)
		case c.Paths && c.Run.shell:
			return Profile{}, fmt.Errorf("%s: %s: paths needs run as a list", OverrideFile, check)
		}
		e := Entry{Check: check, Argv: c.Run.argv, Source: OverrideFile, Hash: hash, Paths: c.Paths, Skip: c.Skip}
		if check == Test && c.Paths {
			e.FileArgv = c.Run.argv
		}
		p.set(e)
	}
	for name := range o.Checks {
		if !slices.Contains(Checks, name) {
			return Profile{}, fmt.Errorf("%s: unknown check %q", OverrideFile, name)
		}
	}
	if o.UI != nil {
		if len(o.UI.DevServer.argv) == 0 || o.UI.URL == "" {
			return Profile{}, fmt.Errorf("%s: ui: needs dev_server and url", OverrideFile)
		}
		p.UI = &UIServer{DevServer: o.UI.DevServer.argv, URL: o.UI.URL, Source: OverrideFile, Hash: hash}
	}
	return p, nil
}

func (p *Profile) set(e Entry) {
	for i := range p.Entries {
		if p.Entries[i].Check == e.Check {
			p.Entries[i] = e
			return
		}
	}
	p.Entries = append(p.Entries, e)
}
