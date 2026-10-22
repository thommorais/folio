package remote

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"strings"
	"time"

	"folio/desktop/internal/domain"
)

type Client struct {
	baseURL string
	webURL  string
	token   func() string
	http    *http.Client
	stream  *http.Client
}

func New(baseURL string, token func() string) *Client {
	return &Client{
		baseURL: strings.TrimRight(baseURL, "/"),
		webURL:  strings.TrimRight(baseURL, "/"),
		token:   token,
		http:    &http.Client{Timeout: 30 * time.Second},
		stream:  &http.Client{},
	}
}

func (c *Client) SetWebURL(webURL string) { c.webURL = strings.TrimRight(webURL, "/") }

type apiError struct {
	status  int
	Message string `json:"message"`
}

func (e apiError) Error() string {
	if e.Message == "" {
		return fmt.Sprintf("%d: request failed", e.status)
	}
	return fmt.Sprintf("%d: %s", e.status, e.Message)
}

func (e apiError) Unwrap() error {
	switch e.status {
	case http.StatusUnauthorized, http.StatusForbidden:
		return domain.ErrUnauthenticated
	case http.StatusNotFound:
		return domain.ErrNotFound
	case http.StatusBadRequest, http.StatusUnprocessableEntity:
		return domain.ErrInvalidInput
	}
	return nil
}

func (c *Client) do(ctx context.Context, method, path string, body, out any) error {
	token := c.token()
	if token == "" {
		return domain.ErrUnauthenticated
	}
	return c.send(ctx, method, path, token, body, out)
}

func (c *Client) send(ctx context.Context, method, path, token string, body, out any) error {
	var payload io.Reader
	if body != nil {
		encoded, err := json.Marshal(body)
		if err != nil {
			return err
		}
		payload = bytes.NewReader(encoded)
	}

	req, err := http.NewRequestWithContext(ctx, method, c.baseURL+path, payload)
	if err != nil {
		return err
	}
	if token != "" {
		req.Header.Set("Authorization", token)
	}
	if body != nil {
		req.Header.Set("Content-Type", "application/json")
	}

	res, err := c.http.Do(req)
	if err != nil {
		if ctx.Err() != nil {
			return ctx.Err()
		}
		return fmt.Errorf("%w: %w", domain.ErrUnreachable, err)
	}
	defer func() { _ = res.Body.Close() }()

	if res.StatusCode >= 400 {
		failure := apiError{status: res.StatusCode}
		_ = json.NewDecoder(res.Body).Decode(&failure)
		return failure
	}

	if out == nil || res.StatusCode == http.StatusNoContent {
		return nil
	}
	return json.NewDecoder(res.Body).Decode(out)
}

func parseTime(raw string) time.Time {
	parsed, err := time.Parse(time.RFC3339, raw)
	if err != nil {
		return time.Time{}
	}
	return parsed
}
