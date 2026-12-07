import { describe, expect, it } from 'vitest'
import { formatAge, relativeDay } from './age'

const now = new Date('2026-12-05T15:00:00')

const ago = (minutes: number) => new Date(now.getTime() - minutes * 60_000)

describe('formatAge', () => {
	it.each([
		[0, 'now'],
		[0.5, 'now'],
		[5, '5m'],
		[59, '59m'],
		[60, '1h'],
		[23 * 60, '23h'],
		[24 * 60, '1d'],
		[13 * 24 * 60, '13d'],
		[14 * 24 * 60, '2w'],
		[62 * 24 * 60, '8w'],
		[70 * 24 * 60, '2mo'],
		[400 * 24 * 60, '1y'],
	])('shows %s minutes as %s', (minutes, label) => {
		expect(formatAge(ago(minutes), now)).toBe(label)
	})

	it('shows a time in the future as now', () => {
		expect(formatAge(ago(-30), now)).toBe('now')
	})
})

describe('relativeDay', () => {
	it('names today and yesterday by the local calendar day', () => {
		expect(relativeDay(new Date('2026-12-05T00:10:00'), now)).toBe('today')
		expect(relativeDay(new Date('2026-12-04T23:50:00'), now)).toBe('yesterday')
		expect(relativeDay(new Date('2026-12-03T12:00:00'), now)).toBe('earlier')
	})
})
