import type { AuthorId } from '../../domain/value-objects/author.vo'

type DirectoryEntry = {
	readonly id: AuthorId
	readonly name: string
}

/**
 * Resolves the people who can see a page, so an author id can be shown as a
 * name. Separate from `SyncPort` because the backend's own user records are not
 * readable by peers: only a team-scoped endpoint can answer this.
 */
type DirectoryPort = {
	load: (page: string) => Promise<ReadonlyArray<DirectoryEntry>>
}

export type { DirectoryEntry, DirectoryPort }
