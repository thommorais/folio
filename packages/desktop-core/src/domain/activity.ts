const ACTIVITY_KINDS = [
	'log',
	'handoff',
	'resolution',
	'journal',
	'doc',
	'decision',
	'interview',
	'feedback',
	'verify',
	'flag',
] as const

type ActivityKind = (typeof ACTIVITY_KINDS)[number]

type InboxItem = {
	readonly id: string
	readonly kind: ActivityKind
	readonly title: string
	readonly preview: string
	readonly projectName: string
	readonly at: Date
	readonly unread: boolean
	readonly href?: string
	readonly projectSlug?: string
}

type RecentRecord = {
	readonly id: string
	readonly kind: ActivityKind
	readonly headline: string
	readonly projectName: string
	readonly ticketTitle?: string
	readonly projectSlug?: string
	readonly ticketSlug?: string
	readonly slug?: string
	readonly branch: string
	readonly at: Date
}

export { ACTIVITY_KINDS }
export type { ActivityKind, InboxItem, RecentRecord }
