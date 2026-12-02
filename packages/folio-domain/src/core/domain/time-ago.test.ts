import { describe, expect, it } from 'vitest'
import { timeAgo } from './time-ago'

const now = new Date('2026-12-01T12:00:00Z')
const before = (ms: number) => new Date(now.getTime() - ms)

const MINUTE = 60_000
const HOUR = 60 * MINUTE
const DAY = 24 * HOUR

describe('timeAgo', () => {
	it('says just now under a minute', () => {
		expect(timeAgo(before(59_000), now)).toBe('just now')
	})

	it('counts minutes under an hour', () => {
		expect(timeAgo(before(MINUTE), now)).toBe('1m ago')
		expect(timeAgo(before(59 * MINUTE), now)).toBe('59m ago')
	})

	it('counts hours under a day', () => {
		expect(timeAgo(before(HOUR), now)).toBe('1h ago')
		expect(timeAgo(before(23 * HOUR + 59 * MINUTE), now)).toBe('23h ago')
	})

	it('counts days from one day on', () => {
		expect(timeAgo(before(DAY), now)).toBe('1d ago')
		expect(timeAgo(before(40 * DAY), now)).toBe('40d ago')
	})

	it('treats a time in the future as just now', () => {
		expect(timeAgo(new Date(now.getTime() + HOUR), now)).toBe('just now')
	})
})
