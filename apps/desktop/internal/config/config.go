package config

import (
	"os"
	"path/filepath"
	"strings"
)

const (
	EnvURL     = "FOLIO_URL"
	EnvHome    = "FOLIO_DESKTOP_CONFIG_DIR"
	DefaultURL = "http://127.0.0.1:8090"
	AppID      = "app.journ.folio.desktop"
)

type Config struct {
	URL         string
	SessionPath string
}

func Load() (Config, error) {
	url := os.Getenv(EnvURL)
	if url == "" {
		url = DefaultURL
	}

	dir, err := dir()
	if err != nil {
		return Config{}, err
	}

	return Config{
		URL:         strings.TrimRight(url, "/"),
		SessionPath: filepath.Join(dir, "session.json"),
	}, nil
}

func dir() (string, error) {
	if dir := os.Getenv(EnvHome); dir != "" {
		return dir, nil
	}
	base, err := os.UserConfigDir()
	if err != nil {
		return "", err
	}
	return filepath.Join(base, "folio-desktop"), nil
}
