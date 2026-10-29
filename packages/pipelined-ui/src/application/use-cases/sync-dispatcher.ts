import type { SyncPort, SyncSnapshot } from '../ports/sync.port'

export type SyncDispatcher = {
	readonly enabled: boolean
	load: (page: string) => Promise<SyncSnapshot | null>
	dispatch: (operation: string, call: (sync: SyncPort) => Promise<void> | undefined) => Promise<void>
}

/**
 * Wraps a SyncPort so the state manager can fire remote writes without ever
 * having to think about rejections: a failing call is reported and dropped, so
 * one dead request cannot break the widget or surface as an unhandled promise.
 */
export const createSyncDispatcher = (source: SyncPort | null | (() => SyncPort | null)): SyncDispatcher => {
	const resolve = (): SyncPort | null => (typeof source === 'function' ? source() : source)

	const report = (sync: SyncPort, error: unknown, operation: string): void => {
		if (!sync.onError) return

		try {
			sync.onError(error, operation)
		} catch {
			// A broken error reporter must not take the widget down with it.
		}
	}

	return {
		get enabled(): boolean {
			return resolve() !== null
		},

		load: async (page: string): Promise<SyncSnapshot | null> => {
			const sync = resolve()
			if (!sync) return null

			try {
				return await sync.load(page)
			} catch (error) {
				report(sync, error, 'load')
				return null
			}
		},

		dispatch: async (operation, call): Promise<void> => {
			const sync = resolve()
			if (!sync) return

			try {
				await call(sync)
			} catch (error) {
				report(sync, error, operation)
			}
		},
	}
}
