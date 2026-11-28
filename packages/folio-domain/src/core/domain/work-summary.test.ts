import { describe, expect, it } from 'vitest'
import { anEntry, anIssue } from '@thom/folio-domain/test/records'
import type { EntryId } from './entry'
import { completedAt, statusBreakdown, weeklyActivity, workTotals } from './work-summary'

// Thursday, so the current week started on Monday the 12th.
const now = new Date(2026, 9, 15, 12)
const day = (d: number) => new Date(2026, 9, d, 9)

describe('completedAt', () => {
	it('dates a resolved ticket by its resolution entry', () => {
		const resolution = anEntry('r1', { kind: 'resolution', createdAt: day(3) })
		const issue = anIssue('a', { status: 'done', resolutionEntry: 'r1' as EntryId, updatedAt: day(9) })

		expect(completedAt(issue, [resolution])).toEqual(day(3))
	})

	it('falls back to the last update when the ticket was closed without a resolution', () => {
		expect(completedAt(anIssue('a', { status: 'done', updatedAt: day(9) }), [])).toEqual(day(9))
	})

	it('is undefined for a ticket that is not done', () => {
		expect(completedAt(anIssue('a', { status: 'cancelled', updatedAt: day(9) }), [])).toBeUndefined()
	})
})

describe('weeklyActivity', () => {
	it('returns one bucket per week, oldest first, ending with the current week', () => {
		const weeks = weeklyActivity([], [], now, 3)

		expect(weeks.map(week => week.start)).toEqual([new Date(2026, 8, 28), new Date(2026, 9, 5), new Date(2026, 9, 12)])
	})

	it('counts done tickets, their points and logs into the week they happened', () => {
		const issues = [
			anIssue('a', { status: 'done', size: 3, updatedAt: day(13) }),
			anIssue('b', { status: 'done', updatedAt: day(6) }),
			anIssue('c', { status: 'open', size: 5, updatedAt: day(13) }),
		]
		const entries = [
			anEntry('l1', { kind: 'log', createdAt: day(14) }),
			anEntry('l2', { kind: 'log', createdAt: day(12) }),
			anEntry('j1', { kind: 'journal', createdAt: day(14) }),
		]

		const [, previous, current] = weeklyActivity(issues, entries, now, 3)

		expect(previous).toMatchObject({ done: 1, points: 0, logs: 0 })
		expect(current).toMatchObject({ done: 1, points: 3, logs: 2 })
	})

	it('drops anything older than the window', () => {
		const issues = [anIssue('a', { status: 'done', updatedAt: day(1) })]

		expect(weeklyActivity(issues, [], now, 2).every(week => week.done === 0)).toBe(true)
	})
})

describe('workTotals', () => {
	it('sums done, points and logs over the trailing window', () => {
		const issues = [
			anIssue('a', { status: 'done', size: 5, updatedAt: day(10) }),
			anIssue('b', { status: 'done', size: 2, updatedAt: new Date(2026, 7, 1) }),
		]
		const entries = [
			anEntry('l1', { kind: 'log', createdAt: day(1) }),
			anEntry('l2', { kind: 'log', createdAt: new Date(2026, 7, 1) }),
		]

		expect(workTotals(issues, entries, now, 30)).toMatchObject({ done: 1, points: 5, logs: 1 })
	})

	it('counts the current open, in-progress and blocked tickets regardless of the window', () => {
		const issues = [
			anIssue('a', { status: 'open' }),
			anIssue('b', { status: 'in_progress' }),
			anIssue('c', { status: 'in_progress' }),
			anIssue('d', { status: 'blocked' }),
			anIssue('e', { status: 'open', blocked: true }),
		]

		expect(workTotals(issues, [], now, 30)).toMatchObject({ open: 2, inProgress: 2, blocked: 2 })
	})
})

describe('statusBreakdown', () => {
	it('counts tickets per status in workflow order, leaving out empty statuses', () => {
		const issues = [
			anIssue('a', { status: 'done' }),
			anIssue('b', { status: 'open' }),
			anIssue('c', { status: 'done' }),
		]

		expect(statusBreakdown(issues)).toEqual([
			{ status: 'open', count: 1 },
			{ status: 'done', count: 2 },
		])
	})
})
