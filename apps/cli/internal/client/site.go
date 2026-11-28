package client

import (
	"net/http"
	"net/url"
)

type Site struct {
	ID        string `json:"id"`
	ProjectID string `json:"project_id"`
	Host      string `json:"host"`
}

func (c *Client) ListSites(ref string) ([]Site, error) {
	var out struct {
		Sites []Site `json:"sites"`
	}
	err := c.do(http.MethodGet, projectPath(ref)+"/sites", nil, &out)
	return out.Sites, err
}

func (c *Client) AddSite(ref, host string) (Site, error) {
	var site Site
	body := struct {
		Host string `json:"host"`
	}{Host: host}
	err := c.do(http.MethodPost, projectPath(ref)+"/sites", body, &site)
	return site, err
}

func (c *Client) RemoveSite(ref, host string) error {
	return c.do(http.MethodDelete, projectPath(ref)+"/sites/"+url.PathEscape(host), nil, nil)
}
