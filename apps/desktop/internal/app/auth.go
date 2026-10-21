package app

import (
	"context"
	"fmt"
	"strings"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type AuthService struct {
	url     string
	gateway ports.AuthGateway
	store   ports.SessionStore
}

var _ ports.AuthUseCase = (*AuthService)(nil)

func NewAuthService(url string, gateway ports.AuthGateway, store ports.SessionStore) *AuthService {
	return &AuthService{url: url, gateway: gateway, store: store}
}

func (s *AuthService) Restore(_ context.Context) (domain.Session, error) {
	session, err := s.store.Load()
	if err != nil || !session.Valid() || session.URL != s.url {
		return domain.Session{}, domain.ErrUnauthenticated
	}
	return session, nil
}

func (s *AuthService) SignIn(ctx context.Context, identity, password string) (domain.Session, error) {
	identity = strings.TrimSpace(identity)
	if identity == "" || password == "" {
		return domain.Session{}, fmt.Errorf("%w: email and password are required", domain.ErrInvalidInput)
	}

	session, err := s.gateway.Login(ctx, identity, password)
	if err != nil {
		return domain.Session{}, err
	}
	session.URL = s.url

	if err := s.store.Save(session); err != nil {
		return domain.Session{}, err
	}
	return session, nil
}

func (s *AuthService) SignOut(_ context.Context) error {
	return s.store.Clear()
}
