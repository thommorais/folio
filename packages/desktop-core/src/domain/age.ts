const MINUTE = 60_000
const HOUR = 60 * MINUTE
const DAY = 24 * HOUR
const WEEK = 7 * DAY
const MONTH = 30 * DAY
const YEAR = 365 * DAY

type RelativeDay = 'today' | 'yesterday' | 'earlier'

const formatAge = (then: Date, now: Date): string => {
	const elapsed = now.getTime() - then.getTime()
	if (elapsed < MINUTE) return 'now'
	if (elapsed < HOUR) return `${Math.floor(elapsed / MINUTE)}m`
	if (elapsed < DAY) return `${Math.floor(elapsed / HOUR)}h`
	if (elapsed < 2 * WEEK) return `${Math.floor(elapsed / DAY)}d`
	if (elapsed < 9 * WEEK) return `${Math.floor(elapsed / WEEK)}w`
	if (elapsed < YEAR) return `${Math.floor(elapsed / MONTH)}mo`
	return `${Math.floor(elapsed / YEAR)}y`
}

const dayKey = (date: Date): string =>
	[date.getFullYear(), date.getMonth() + 1, date.getDate()].map(part => String(part).padStart(2, '0')).join('-')

const relativeDay = (date: Date, now: Date): RelativeDay => {
	const yesterday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1)
	if (dayKey(date) === dayKey(now)) return 'today'
	if (dayKey(date) === dayKey(yesterday)) return 'yesterday'
	return 'earlier'
}

export { dayKey, formatAge, relativeDay }
export type { RelativeDay }
