package domain

import "errors"

var (
	ErrUnauthenticated = errors.New("not signed in")
	ErrInvalidInput    = errors.New("invalid input")
	ErrNotFound        = errors.New("not found")
	ErrUnreachable     = errors.New("cannot reach the server")
)
