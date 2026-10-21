package remote

import (
	"context"
	"errors"
	"fmt"
	"net/http"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

var _ ports.AuthGateway = (*Client)(nil)

func (c *Client) Login(ctx context.Context, identity, password string) (domain.Session, error) {
	var body struct {
		Token  string `json:"token"`
		Record struct {
			Email string `json:"email"`
			Name  string `json:"name"`
		} `json:"record"`
	}
	in := map[string]string{"identity": identity, "password": password}

	err := c.send(ctx, http.MethodPost, "/api/collections/users/auth-with-password", "", in, &body)
	var failure apiError
	if errors.As(err, &failure) && failure.status == http.StatusBadRequest {
		return domain.Session{}, fmt.Errorf("%w: %s", domain.ErrUnauthenticated, failure.Message)
	}
	if err != nil {
		return domain.Session{}, err
	}

	return domain.Session{Token: body.Token, Email: body.Record.Email, Name: body.Record.Name}, nil
}
