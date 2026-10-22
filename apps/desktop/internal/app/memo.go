package app

import "sync"

type memo[T any] struct {
	mu         sync.Mutex
	value      T
	ok         bool
	generation int
}

func (m *memo[T]) get(load func() (T, error)) (T, error) {
	m.mu.Lock()
	if m.ok {
		defer m.mu.Unlock()
		return m.value, nil
	}
	generation := m.generation
	m.mu.Unlock()

	value, err := load()
	if err != nil {
		return value, err
	}
	m.mu.Lock()
	if m.generation == generation {
		m.value, m.ok = value, true
	}
	m.mu.Unlock()
	return value, nil
}

func (m *memo[T]) forget() {
	m.mu.Lock()
	var zero T
	m.value, m.ok = zero, false
	m.generation++
	m.mu.Unlock()
}
