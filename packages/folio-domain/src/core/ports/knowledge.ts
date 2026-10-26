import type { Result } from '@thom/folio-domain/lib/result'
import type { ChangeSignal, Live } from './live'

// Knowledge is durable, reusable notes: a tip, a snippet, a fix worth keeping.
// It is the one resource with no project, so unlike every other port here
// nothing it takes is scoped to one.
type Knowledge = {
	readonly id: string
	readonly slug: string
	readonly title: string
	readonly body: string
	// Empty when the note belongs to no project, which is the common case. It
	// records where the note was learned and does not restrict who may read it.
	readonly projectId: string
	readonly tags: readonly string[]
	readonly createdAt: Date
	readonly updatedAt: Date
}

type KnowledgeFilter = {
	readonly text?: string
	readonly tags?: readonly string[]
	readonly limit?: number
}

type KnowledgePort = {
	readonly list: (filter?: KnowledgeFilter) => Promise<Result<readonly Knowledge[]>>
	// Takes an id or a slug: the slug namespace is global, so no project is
	// needed to resolve one.
	readonly get: (ref: string) => Promise<Result<Knowledge>>
}

type KnowledgeLives = {
	readonly list: ChangeSignal<void>
	readonly record: Live<Knowledge, string>
}

export type { Knowledge, KnowledgeFilter, KnowledgeLives, KnowledgePort }
