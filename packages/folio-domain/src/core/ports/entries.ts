import type { Sort, EntrySortField } from './sort'
import type { Result } from '@thom/folio-domain/lib/result'
import type { Entry, EntryKind } from '../domain/entry'

type EntryFilter = {
	readonly id?: string
	readonly sort?: Sort<EntrySortField>
	readonly kind?: EntryKind
	readonly kinds?: readonly EntryKind[]
	readonly issueId?: string
	readonly planId?: string
	readonly branch?: string
	readonly externalRef?: string
	readonly tags?: readonly string[]
	readonly search?: string
	readonly limit?: number
	readonly offset?: number
}

type EntryQuery = {
	readonly project: string
	readonly filter: EntryFilter
}

type EntriesPort = {
	readonly count: (project: string, filter?: EntryFilter) => Promise<Result<number>>
	readonly list: (project: string, filter?: EntryFilter) => Promise<Result<ReadonlyArray<Entry>>>
	readonly get: (project: string, slug: string) => Promise<Result<Entry>>
	readonly getById: (project: string, id: string) => Promise<Result<Entry>>
}

export type { EntriesPort, EntryFilter, EntryQuery }
