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
}

type RecentRecord = {
	readonly id: string
	readonly kind: ActivityKind
	readonly headline: string
	readonly projectName: string
	readonly ticketTitle?: string
	readonly branch: string
	readonly at: Date
}

export { ACTIVITY_KINDS }
export type { ActivityKind, InboxItem, RecentRecord }
