package kit

import (
	"math"
	"testing"
)

func TestSheetSpringSettlesWithoutBounce(t *testing.T) {
	initial := spring{}
	previous := float64(0)
	for frame := 0; frame <= 18; frame++ {
		state := initial.advance(1, 50, float64(frame)*0.01)
		if state.value < previous || state.value > 1 {
			t.Fatalf("entrance bounced at frame %d: %+v", frame, state)
		}
		previous = state.value
	}
	if math.Abs(1-previous) > 0.002 {
		t.Fatalf("entrance did not settle: %f", previous)
	}
}

func TestSheetSpringReversalPreservesMomentum(t *testing.T) {
	opening := (spring{}).advance(1, 50, 0.04)
	reversed := opening.advance(0, 80, 0)
	if reversed != opening {
		t.Fatalf("reversal jumped from %+v to %+v", opening, reversed)
	}
	next := reversed.advance(0, 80, 0.000001)
	if next.velocity <= 0 || math.Abs(next.velocity-opening.velocity) > 0.02 {
		t.Fatalf("reversal discarded momentum: %+v to %+v", opening, next)
	}
	closed := reversed.advance(0, 80, 0.12)
	if math.Abs(closed.value) > 0.002 {
		t.Fatalf("exit did not settle: %+v", closed)
	}
}

func TestSheetSpringDoesNotDependOnFrameRate(t *testing.T) {
	initial := spring{value: 0.4, velocity: 3}
	continuous := initial.advance(1, 50, 0.1)
	frames := initial
	for range 10 {
		frames = frames.advance(1, 50, 0.01)
	}
	if math.Abs(frames.value-continuous.value) > 1e-10 || math.Abs(frames.velocity-continuous.velocity) > 1e-10 {
		t.Fatalf("frame rate changed spring: %+v vs %+v", frames, continuous)
	}
}
