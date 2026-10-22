package remote

import (
	"bufio"
	"context"
	"encoding/json"
	"fmt"
	"net/http"
	"strings"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

var _ ports.ChangeFeed = (*Client)(nil)

var collections = []struct {
	name  string
	topic domain.Topic
}{
	{"journ_clients", domain.TopicClients},
	{"journ_domains", domain.TopicDomains},
	{"journ_projects", domain.TopicProjects},
	{"journ_issues", domain.TopicIssues},
	{"journ_issue_links", domain.TopicIssues},
	{"journ_plans", domain.TopicPlans},
	{"journ_entries", domain.TopicEntries},
	{"journ_knowledge", domain.TopicKnowledge},
}

func (c *Client) Watch(ctx context.Context, topics []domain.Topic, ready func(), changed func(domain.Change)) error {
	token := c.token()
	if token == "" {
		return domain.ErrUnauthenticated
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, c.baseURL+"/api/realtime", nil)
	if err != nil {
		return err
	}
	req.Header.Set("Accept", "text/event-stream")
	res, err := c.stream.Do(req)
	if err != nil {
		if ctx.Err() != nil {
			return ctx.Err()
		}
		return fmt.Errorf("%w: %w", domain.ErrUnreachable, err)
	}
	defer func() { _ = res.Body.Close() }()
	if res.StatusCode >= 400 {
		return apiError{status: res.StatusCode}
	}

	reader := bufio.NewReader(res.Body)
	for {
		name, data, err := readEvent(reader)
		if err != nil {
			if ctx.Err() != nil {
				return ctx.Err()
			}
			return fmt.Errorf("%w: %w", domain.ErrUnreachable, err)
		}
		if name == "PB_CONNECT" {
			var connect struct {
				ClientID string `json:"clientId"`
			}
			if err := json.Unmarshal(data, &connect); err != nil {
				return err
			}
			body := map[string]any{"clientId": connect.ClientID, "subscriptions": subscriptions(topics)}
			if err := c.send(ctx, http.MethodPost, "/api/realtime", token, body, nil); err != nil {
				return err
			}
			ready()
			continue
		}
		topic, ok := topicOf(name)
		if !ok {
			continue
		}
		var event struct {
			Record struct {
				ID      string `json:"id"`
				Project string `json:"project"`
			} `json:"record"`
		}
		if json.Unmarshal(data, &event) == nil {
			changed(domain.Change{Topic: topic, ID: event.Record.ID, ProjectID: event.Record.Project})
		}
	}
}

func subscriptions(topics []domain.Topic) []string {
	var out []string
	for _, topic := range topics {
		for _, collection := range collections {
			if collection.topic == topic {
				out = append(out, collection.name+"/*")
			}
		}
	}
	return out
}

func topicOf(event string) (domain.Topic, bool) {
	name, _, _ := strings.Cut(event, "/")
	for _, collection := range collections {
		if collection.name == name {
			return collection.topic, true
		}
	}
	return "", false
}

func readEvent(reader *bufio.Reader) (string, []byte, error) {
	var name string
	var data []byte
	for {
		line, err := reader.ReadString('\n')
		if err != nil {
			return "", nil, err
		}
		line = strings.TrimRight(line, "\r\n")
		if line == "" {
			if name != "" || len(data) > 0 {
				return name, data, nil
			}
			continue
		}
		field, value, _ := strings.Cut(line, ":")
		value = strings.TrimPrefix(value, " ")
		switch field {
		case "event":
			name = value
		case "data":
			if len(data) > 0 {
				data = append(data, '\n')
			}
			data = append(data, value...)
		}
	}
}
