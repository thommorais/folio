type FlaggedRecord = 'ticket' | 'doc' | 'decision' | 'session'

type Flag = {
	readonly kind: string
	readonly record: FlaggedRecord
	readonly id: string
	readonly slug: string
	readonly title: string
	readonly reason: string
	readonly at: Date
}

export type { Flag, FlaggedRecord }
