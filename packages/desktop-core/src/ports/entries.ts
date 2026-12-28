import type { Safe } from '@thom/safe-return'
import type { RecentRecord } from '../domain/activity'
import type { Entry, EntryKind } from '../domain/entry'

const EntriesError = {
	NotFound: 'not-found',
	Unavailable: 'unavailable',
} as const

type EntriesError = (typeof EntriesError)[keyof typeof EntriesError]

type EntryQuery = {
	readonly kind?: EntryKind
	readonly ticket?: string
	readonly plan?: string
}

type EntryDraft = {
	readonly kind: 'journal' | 'doc' | 'log'
	readonly title: string
	readonly body: string
	readonly tags?: readonly string[]
	readonly ticket?: string
	readonly plan?: string
	readonly slug?: string
}

type EntriesPort = {
	readonly create: (project: string, draft: EntryDraft) => Promise<Safe<Entry, EntriesError>>
	readonly list: (project: string, query: EntryQuery) => Promise<Safe<readonly Entry[], EntriesError>>
	readonly save: (project: string, entry: string, body: string) => Promise<Safe<Entry, EntriesError>>
	readonly forTicket: (project: string, ticket: string) => Promise<Safe<readonly Entry[], EntriesError>>
	readonly recent: (limit: number) => Promise<Safe<readonly RecentRecord[], EntriesError>>
}

export { EntriesError }
export type { EntriesPort, EntryDraft, EntryQuery }
