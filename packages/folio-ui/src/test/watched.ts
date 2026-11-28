import type { Live } from '@thom/folio-domain/core/ports/live'
import { act } from '@testing-library/react'

type Identified = { readonly id: string }

type Handler = (event: { readonly action: string; readonly record: Identified }) => void

const watchedOf = <T extends Identified>(initial: readonly T[]) => {
	let rows: readonly T[] = initial
	const handlers = new Set<Handler>()

	const live: Live<T, string> = {
		source: {
			client: {
				filter: expr => expr,
				collection: () => ({
					getList: async (page, perPage) => ({
						page,
						perPage,
						totalItems: rows.length,
						totalPages: 1,
						items: rows.slice(0, perPage),
					}),
					subscribe: async (_topic, handler) => {
						handlers.add(handler as Handler)
						return async () => {
							handlers.delete(handler as Handler)
						}
					},
				}),
			},
			collection: 'watched',
			map: row => row,
			connection: { onReconnect: () => () => {} },
		},
		options: () => ({}),
	}

	return {
		live,
		serve: (next: readonly T[]) => {
			rows = next
		},
		change: () =>
			act(async () => {
				for (const handler of handlers) handler({ action: 'update', record: { id: 'x' } })
			}),
	}
}

export { watchedOf }
