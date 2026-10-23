package config

import (
	"os"
	"path/filepath"
)

const EnvClaudeDir = "CLAUDE_CONFIG_DIR"

type AgentDirs struct {
	Folio  string
	Claude string
}

func LoadAgentDirs() (AgentDirs, error) {
	home, err := os.UserHomeDir()
	if err != nil {
		return AgentDirs{}, err
	}
	claude := os.Getenv(EnvClaudeDir)
	if claude == "" {
		claude = filepath.Join(home, ".claude")
	}
	return AgentDirs{Folio: filepath.Join(home, ".folio"), Claude: claude}, nil
}
