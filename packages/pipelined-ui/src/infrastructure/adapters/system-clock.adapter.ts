import type { ClockPort } from '../../application/ports/clock.port'

export const createSystemClockAdapter = (): ClockPort => ({
	now: () => Date.now(),
})
