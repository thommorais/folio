package kit

import (
	"math"
	"time"

	"fyne.io/fyne/v2"
)

const ReduceMotionPreference = "reduceMotion"

type spring struct {
	value, velocity float64
}

func (s spring) advance(target, frequency, seconds float64) spring {
	displacement := s.value - target
	coefficient := s.velocity + frequency*displacement
	decay := math.Exp(-frequency * seconds)
	return spring{
		value:    target + (displacement+coefficient*seconds)*decay,
		velocity: (s.velocity - frequency*coefficient*seconds) * decay,
	}
}

type springMotion struct {
	state      spring
	animation  *fyne.Animation
	generation int
}

func motionEnabled() bool {
	a := fyne.CurrentApp()
	return a.Settings().ShowAnimations() && !a.Preferences().Bool(ReduceMotionPreference)
}

func (m *springMotion) stop() {
	m.generation++
	if m.animation != nil {
		m.animation.Stop()
		m.animation = nil
	}
}

func (m *springMotion) to(target float64, duration time.Duration, frequency float64, update func(float32), done func()) {
	m.stop()
	finish := func() {
		m.stop()
		m.state = spring{value: target}
		update(float32(target))
		if done != nil {
			done()
		}
	}
	if !motionEnabled() {
		finish()
		return
	}
	start := m.state
	generation := m.generation
	m.animation = fyne.NewAnimation(duration, func(progress float32) {
		if generation != m.generation {
			return
		}
		if progress >= 1 || !motionEnabled() {
			finish()
			return
		}
		m.state = start.advance(target, frequency, float64(progress)*duration.Seconds())
		update(float32(m.state.value))
	})
	m.animation.Curve = fyne.AnimationLinear
	m.animation.Start()
}
