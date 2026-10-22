package ui

import (
	"errors"
	"testing"
	"time"
)

func TestParallelRunsTasksTogether(t *testing.T) {
	first, second := make(chan struct{}), make(chan struct{})
	done := make(chan error, 1)
	go func() {
		done <- parallel(
			func() error { close(first); <-second; return nil },
			func() error { close(second); <-first; return nil },
		)
	}()
	select {
	case err := <-done:
		if err != nil {
			t.Fatalf("parallel = %v", err)
		}
	case <-time.After(time.Second):
		t.Fatal("tasks ran one after another")
	}
}

func TestParallelReturnsFirstErrorInTaskOrder(t *testing.T) {
	early, late := errors.New("early"), errors.New("late")
	err := parallel(
		func() error { time.Sleep(20 * time.Millisecond); return early },
		func() error { return late },
		func() error { return nil },
	)
	if err != early {
		t.Fatalf("parallel = %v, want %v", err, early)
	}
}
