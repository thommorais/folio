import type { Doc } from '../../domain/entities/doc.entity'
import type { Thread } from '../../domain/entities/thread.entity'
import type { Preferences } from '../../domain/value-objects/preferences.vo'

export type StoredData = {
	readonly threads: ReadonlyArray<Thread>
	readonly docs: ReadonlyArray<Doc>
	readonly preferences: Preferences
}

export type LoadedData = StoredData & {
	/** False when storage held no position yet, so a host default may seed it. */
	readonly hasStoredPosition: boolean
}

export type StoragePort = {
	load: (key: string) => LoadedData
	save: (key: string, data: StoredData) => void
}
