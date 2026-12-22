import { describe, expect, it } from 'vitest'
import { dayOf, formatDay } from './day'

describe('calendar days', () => {
	it('keeps the stored day in every time zone', () => {
		const due = new Date('2026-12-24T00:00:00Z')

		expect(dayOf(due)).toBe('2026-12-24')
		expect(formatDay(due)).toBe('24 Dec 2026')
	})
})
