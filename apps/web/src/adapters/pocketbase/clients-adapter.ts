import type { Client } from '_/core/domain/client'
import { clientId as toClientId } from '_/core/domain/client'
import type { ClientFilter, ClientsPort } from '_/core/ports/clients'
import type { Unsubscribe } from '_/core/ports/subscription'
import { err, ok, type Result } from '_/lib/result'
import { tryCatch } from '_/lib/try-catch'
import { Collections, type JournClientsResponse } from '_/pocketbase-types'
import { getPocketBaseClient } from './client'
import { keyed } from './request-key'
import { filterFor } from './filter-builder'
import { paginate } from './paginate'
import { subscribeToRecord } from './subscribe-to-record'

type ClientColumns = {
	slug: string
	name: string
	created: Date
	updated: Date
}

const columns = (filter: ClientFilter) =>
	filterFor<ClientColumns>()([{ field: 'name', comparator: 'contains', value: filter.search }])

const toClient = (record: JournClientsResponse): Client => ({
	id: toClientId(record.id),
	slug: record.slug,
	name: record.name,
	site: record.site ?? '',
	logo: record.logo ?? '',
	descr: record.descr ?? '',
	createdAt: new Date(record.created),
	updatedAt: new Date(record.updated),
})

const createClientsAdapter = (): ClientsPort => {
	const client = getPocketBaseClient()
	const clients = () => client.collection(Collections.JournClients)

	return {
		list: async (filter: ClientFilter = {}): Promise<Result<readonly Client[]>> => {
			const { expr, params } = columns(filter)

			const { data, error } = await tryCatch(
				paginate<JournClientsResponse>(
					clients(),
					filter,
					keyed('clients.list', {
						filter: client.filter(expr, params),
						sort: 'name',
					}),
				),
			)

			return error
				? err(new Error(`Failed to list clients: ${error.message}`, { cause: error }))
				: ok(data.map(toClient))
		},

		get: async (ref: string): Promise<Result<Client>> => {
			const { expr, params } = filterFor<ClientColumns>()([{ field: 'slug', comparator: 'eq', value: ref }])

			const { data, error } = await tryCatch(
				clients().getFirstListItem<JournClientsResponse>(client.filter(expr, params), keyed('clients.get', {})),
			)

			return error
				? err(new Error(`Failed to load client ${ref}: ${error.message}`, { cause: error }))
				: ok(toClient(data))
		},

		subscribeToRecord: async (id, onChange, onGone): Promise<Result<Unsubscribe>> =>
			subscribeToRecord(clients(), id, toClient, onChange, onGone, 'client'),
	}
}

export { columns, createClientsAdapter, toClient }
