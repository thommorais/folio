import { dayKey } from './age'

const ENTRY_KINDS = ['journal', 'doc', 'log', 'handoff', 'resolution'] as const

type EntryKind = (typeof ENTRY_KINDS)[number]

type HandoffOutcome = 'succeeded' | 'failed'

type VerifyCounts = {
	readonly runId: string
	readonly passed: number
	readonly failed: number
}

type VerifyRun = VerifyCounts & { readonly at: Date }

type Entry = {
	readonly id: string
	readonly projectId: string
	readonly ticketId?: string
	readonly planId?: string
	readonly kind: EntryKind
	readonly slug?: string
	readonly title: string
	readonly body: string
	readonly branch: string
	readonly pr: string
	readonly externalRef?: string
	readonly outcome?: HandoffOutcome
	readonly verify?: VerifyCounts
	readonly createdBy: string
	readonly tags: readonly string[]
	readonly createdAt: Date
	readonly updatedAt: Date
	readonly archived?: boolean
	readonly updatedBy?: string
	readonly archivedAt?: Date
	readonly archivedBy?: string
}

type EntryDay = {
	readonly day: string
	readonly date: Date
	readonly entries: readonly Entry[]
}

const entryHeadline = (entry: Entry): string => {
	if (entry.title.trim() !== '') return entry.title.trim()
	const line = entry.body.split('\n').find(text => text.trim() !== '') ?? ''

	return line.replace(/^\s*#+\s*/, '').trim()
}

const latestVerifyRun = (entries: readonly Entry[]): VerifyRun | undefined =>
	entries.reduce<VerifyRun | undefined>((latest, entry) => {
		if (!entry.verify || entry.archived || (latest && latest.at >= entry.createdAt)) return latest
		return { ...entry.verify, at: entry.createdAt }
	}, undefined)

const groupEntriesByDay = (entries: readonly Entry[]): readonly EntryDay[] =>
	entries.reduce<EntryDay[]>((days, entry) => {
		const day = dayKey(entry.createdAt)
		const last = days.at(-1)
		if (last?.day === day) return [...days.slice(0, -1), { ...last, entries: [...last.entries, entry] }]
		return [...days, { day, date: entry.createdAt, entries: [entry] }]
	}, [])

export { ENTRY_KINDS, entryHeadline, groupEntriesByDay, latestVerifyRun }
export type { Entry, EntryDay, EntryKind, HandoffOutcome, VerifyRun }
