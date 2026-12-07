import type { Clock } from '@thom/desktop-core/ports/clock'

const DEMO_NOW = '2026-12-05T15:00:00'

const createFixedClock = (at: string = DEMO_NOW): Clock => {
	const time = new Date(at).getTime()

	return { now: () => new Date(time) }
}

const createDemoClock = (realNow: () => number = Date.now): Clock => {
	const start = new Date(DEMO_NOW).getTime()
	const startedAt = realNow()

	return { now: () => new Date(start + realNow() - startedAt) }
}

const hoursBefore = (hours: number, at: string = DEMO_NOW): Date => new Date(new Date(at).getTime() - hours * 3_600_000)

export { createDemoClock, createFixedClock, DEMO_NOW, hoursBefore }
