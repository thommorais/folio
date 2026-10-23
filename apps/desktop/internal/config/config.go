package config

import (
	"os"
	"path/filepath"
	"strings"
)

const (
	EnvURL     = "FOLIO_URL"
	EnvWebURL  = "FOLIO_WEB_URL"
	EnvHome    = "FOLIO_DESKTOP_CONFIG_DIR"
	DefaultURL = "https://folio.journ.app"
	AppID      = "app.journ.folio.desktop"
)

type Config struct {
	URL         string
	WebURL      string
	SessionPath string
}

func Load() (Config, error) {
	url := os.Getenv(EnvURL)
	if url == "" {
		url = DefaultURL
	}
	webURL := os.Getenv(EnvWebURL)
	if webURL == "" {
		webURL = url
	}

	dir, err := dir()
	if err != nil {
		return Config{}, err
	}

	return Config{
		URL:         strings.TrimRight(url, "/"),
		WebURL:      strings.TrimRight(webURL, "/"),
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
