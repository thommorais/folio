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

type memos[K comparable, V any] struct {
	mu    sync.Mutex
	items map[K]*memo[V]
}

func (m *memos[K, V]) get(key K, load func() (V, error)) (V, error) {
	m.mu.Lock()
	if m.items == nil {
		m.items = map[K]*memo[V]{}
	}
	item, ok := m.items[key]
	if !ok {
		item = &memo[V]{}
		m.items[key] = item
	}
	m.mu.Unlock()
	return item.get(load)
}

func (m *memos[K, V]) forget(match func(K) bool) {
	m.mu.Lock()
	defer m.mu.Unlock()
	for key, item := range m.items {
		if match(key) {
			item.forget()
			delete(m.items, key)
		}
	}
}

func everything[K any](K) bool { return true }
