import { ENTRY_KIND, type Entry } from './entry'
import { ISSUE_STATUS, ISSUE_STATUSES, type Issue, type IssueStatus } from './issue'

type WeekActivity = {
	readonly start: Date
	readonly done: number
	readonly points: number
	readonly logs: number
}

type WorkTotals = {
	readonly done: number
	readonly points: number
	readonly logs: number
	readonly open: number
	readonly inProgress: number
	readonly blocked: number
}

type StatusCount = {
	readonly status: IssueStatus
	readonly count: number
}

const DAY_MS = 24 * 60 * 60 * 1000

// A ticket can be moved to done from the status menu without writing a
// resolution, so the last update stands in for the close date there.
const completedAt = (issue: Issue, entries: readonly Entry[]): Date | undefined => {
	if (issue.status !== ISSUE_STATUS.DONE) return undefined

	const resolution = entries.find(entry => entry.id === issue.resolutionEntry)
	return resolution?.createdAt ?? issue.updatedAt
}

const startOfWeek = (date: Date): Date => {
	const start = new Date(date.getFullYear(), date.getMonth(), date.getDate())
	start.setDate(start.getDate() - ((start.getDay() + 6) % 7))
	return start
}

const weeklyActivity = (
	issues: readonly Issue[],
	entries: readonly Entry[],
	now: Date,
	weeks: number,
): readonly WeekActivity[] => {
	const current = startOfWeek(now)
	const starts = Array.from({ length: weeks }, (_, index) => {
		const start = new Date(current)
		start.setDate(start.getDate() - 7 * (weeks - 1 - index))
		return start
	})

	const bucketOf = (date: Date): number => starts.findLastIndex(start => start.getTime() <= date.getTime())

	const buckets = starts.map(start => ({ start, done: 0, points: 0, logs: 0 }))

	for (const issue of issues) {
		const closed = completedAt(issue, entries)
		const bucket = closed === undefined ? -1 : bucketOf(closed)
		if (bucket < 0) continue
		buckets[bucket]!.done += 1
		buckets[bucket]!.points += issue.size ?? 0
	}

	for (const entry of entries) {
		if (entry.kind !== ENTRY_KIND.LOG) continue
		const bucket = bucketOf(entry.createdAt)
		if (bucket >= 0) buckets[bucket]!.logs += 1
	}

	return buckets
}

const workTotals = (issues: readonly Issue[], entries: readonly Entry[], now: Date, days: number): WorkTotals => {
	const since = now.getTime() - days * DAY_MS
	const recent = (date: Date | undefined): boolean => date !== undefined && date.getTime() >= since

	const done = issues.filter(issue => recent(completedAt(issue, entries)))

	return {
		done: done.length,
		points: done.reduce((sum, issue) => sum + (issue.size ?? 0), 0),
		logs: entries.filter(entry => entry.kind === ENTRY_KIND.LOG && recent(entry.createdAt)).length,
		open: issues.filter(issue => issue.status === ISSUE_STATUS.OPEN).length,
		inProgress: issues.filter(issue => issue.status === ISSUE_STATUS.IN_PROGRESS).length,
		blocked: issues.filter(issue => issue.status === ISSUE_STATUS.BLOCKED || issue.blocked).length,
	}
}

const statusBreakdown = (issues: readonly Issue[]): readonly StatusCount[] =>
	ISSUE_STATUSES.map(status => ({ status, count: issues.filter(issue => issue.status === status).length })).filter(
		({ count }) => count > 0,
	)

export { completedAt, statusBreakdown, weeklyActivity, workTotals }
export type { StatusCount, WeekActivity, WorkTotals }
