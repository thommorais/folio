import { describe, expect, it } from 'vitest'
import { elapsedOn, pauseClock, restartClock, resumeClock } from './ticker-clock'

describe('ticker clock', () => {
	it('counts time while it runs', () => {
		expect(elapsedOn(restartClock(false, 1000), 1500)).toBe(500)
	})

	it('stops counting while paused', () => {
		const paused = pauseClock(restartClock(false, 1000), 1400)

		expect(elapsedOn(paused, 9000)).toBe(400)
	})

	it('keeps the time from before a pause after it resumes', () => {
		const resumed = resumeClock(pauseClock(restartClock(false, 1000), 1400), 5000)

		expect(elapsedOn(resumed, 5100)).toBe(500)
	})

	it('ignores a second pause', () => {
		const once = pauseClock(restartClock(false, 1000), 1400)

		expect(pauseClock(once, 3000)).toEqual(once)
	})

	it('ignores a resume while running', () => {
		const running = restartClock(false, 1000)

		expect(resumeClock(running, 3000)).toEqual(running)
	})

	it('restarts paused when the ticker is paused', () => {
		const clock = restartClock(true, 1000)

		expect(elapsedOn(clock, 4000)).toBe(0)
		expect(elapsedOn(resumeClock(clock, 4000), 4200)).toBe(200)
	})
})
