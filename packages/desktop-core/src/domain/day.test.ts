import { describe, expect, it } from 'vitest'
import { dayOf, formatDay, localDay } from './day'

describe('calendar days', () => {
	it('keeps the stored day in every time zone', () => {
		const due = new Date('2026-12-24T00:00:00Z')

		expect(dayOf(due)).toBe('2026-12-24')
		expect(formatDay(due)).toBe('24 Dec 2026')
	})

	it('reads today from the local clock', () => {
		expect(localDay(new Date(2026, 0, 5, 0, 30))).toBe('2026-01-05')
		expect(localDay(new Date(2026, 11, 22, 23, 30))).toBe('2026-12-22')
	})
})
