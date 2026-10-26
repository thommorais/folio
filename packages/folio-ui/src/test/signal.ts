import type { Live } from '@thom/folio-domain/core/ports/live'
import { act } from '@testing-library/react'

type Handler = (event: { readonly action: string; readonly record: { readonly id: string; readonly updated: string } }) => void

const signalOf = <TQuery = unknown>() => {
	const handlers = new Set<Handler>()
	const reconnects = new Set<() => void>()
	let version = 0

	const signal: Live<{ readonly id: string; readonly updated: string }, TQuery> = {
		source: {
			client: {
				filter: expr => expr,
				collection: () => ({
					getList: async (page, perPage) => ({ page, perPage, totalItems: 1, totalPages: 1, items: [{ id: 'x', updated: String(version) }] }),
					subscribe: async (_topic, handler) => {
						handlers.add(handler as Handler)
						return async () => {
							handlers.delete(handler as Handler)
						}
					},
				}),
			},
			collection: 'signal',
			map: row => row,
			connection: {
				onReconnect: listener => {
					reconnects.add(listener)
					return () => {
						reconnects.delete(listener)
					}
				},
			},
		},
		options: () => ({ perPage: 1 }),
	}

	return {
		signal,
		subscribed: () => handlers.size,
		reconnect: () =>
			act(async () => {
				version += 1
				for (const listener of reconnects) listener()
			}),
		change: () =>
			act(async () => {
				version += 1
				for (const handler of handlers) handler({ action: 'update', record: { id: 'x', updated: String(version) } })
			}),
	}
}

export { signalOf }
