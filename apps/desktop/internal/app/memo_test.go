package app

import "testing"

func TestMemoDropsLoadThatRacedWithForget(t *testing.T) {
	var m memo[int]
	calls := 0
	load := func() (int, error) {
		calls++
		if calls == 1 {
			m.forget()
		}
		return calls, nil
	}

	if got, _ := m.get(load); got != 1 {
		t.Fatalf("first get %d", got)
	}
	if got, _ := m.get(load); got != 2 {
		t.Fatalf("second get %d, want a fresh load", got)
	}
	if got, _ := m.get(load); got != 2 || calls != 2 {
		t.Fatalf("third get %d after %d loads, want cached 2", got, calls)
	}
}
