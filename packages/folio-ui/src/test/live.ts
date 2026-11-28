import type { Live } from '@thom/folio-domain/core/ports/live'

type Identified = Record<'id', unknown>

const liveOf = <TEntity extends Identified, TQuery = unknown>(rows: readonly TEntity[]): Live<TEntity, TQuery> => ({
	source: {
		client: {
			filter: expr => expr,
			collection: () => ({
				getList: async (page, perPage) => ({
					page,
					perPage,
					totalItems: rows.length,
					totalPages: 1,
					items: rows,
				}),
				subscribe: async () => async () => {},
			}),
		},
		collection: 'fake',
		map: row => row,
		connection: { onReconnect: () => () => {} },
	},
	options: () => ({}),
})

export { liveOf }
