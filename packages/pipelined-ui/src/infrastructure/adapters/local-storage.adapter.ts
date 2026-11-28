import type { LoadedData, StoragePort, StoredData } from '../../application/ports/storage.port'
import { isDoc } from '../../domain/entities/doc.entity'
import { isThread } from '../../domain/entities/thread.entity'
import { createInitialPreferences, isWidgetPosition, parsePosition } from '../../domain/value-objects/preferences.vo'

const EMPTY_DATA: LoadedData = {
	threads: [],
	docs: [],
	preferences: createInitialPreferences(),
	hasStoredPosition: false,
}

export const createLocalStorageAdapter = (): StoragePort => ({
	load: (key: string): LoadedData => {
		try {
			const stored = localStorage.getItem(key)
			if (!stored) return EMPTY_DATA

			const parsed = JSON.parse(stored)
			if (typeof parsed !== 'object' || parsed === null) return EMPTY_DATA

			const rawThreads = Array.isArray(parsed.threads) ? parsed.threads : []
			const rawDocs = Array.isArray(parsed.docs) ? parsed.docs : []

			const threads = rawThreads.filter(isThread)
			const docs = rawDocs.filter(isDoc)

			if (threads.length !== rawThreads.length) {
				console.warn(
					`Discarded ${rawThreads.length - threads.length} incompatible thread(s) from storage key "${key}".`,
				)
			}

			if (docs.length !== rawDocs.length) {
				console.warn(`Discarded ${rawDocs.length - docs.length} incompatible doc(s) from storage key "${key}".`)
			}

			const defaults = createInitialPreferences()
			const storedPosition = parsed.preferences?.position
			const preferences = { position: parsePosition(storedPosition, defaults.position) }

			return { threads, docs, preferences, hasStoredPosition: isWidgetPosition(storedPosition) }
		} catch (error) {
			console.error('Failed to load widget data from localStorage:', error)
			return EMPTY_DATA
		}
	},

	save: (key: string, data: StoredData): void => {
		try {
			localStorage.setItem(key, JSON.stringify(data))
		} catch (error) {
			console.error('Failed to save widget data to localStorage:', error)
		}
	},
})
