import { renderHook, waitFor } from '@testing-library/react'
import type { Client as PbClient } from '@thom/pb/client'
import type { Connection } from '@thom/pb/realtime'
import { type Client, clientId } from '@thom/folio-domain/core/domain/client'
import type { ClientFilter } from '@thom/folio-domain/core/ports/clients'
import type { Live } from '@thom/folio-domain/core/ports/live'
import { Status } from '@thom/folio-domain/lib/async-status'
import { describe, expect, it, vi } from 'vitest'
import { type Container, ContainerProvider } from './container'
import { useClients } from './use-clients'

type Row = { readonly id: string; readonly name: string }

const at = new Date('2026-01-01')

const toClient = ({ id, name }: Row): Client => ({
	id: clientId(id),
	slug: name.toLowerCase(),
	name,
	site: '',
	logo: '',
	descr: '',
	createdAt: at,
	updatedAt: at,
})

const connection: Connection = { onReconnect: () => () => {} }

const setup = (read: () => Promise<readonly Row[]>) => {
	const options = vi.fn((_filter: ClientFilter) => ({ perPage: 7 }))

	const client: PbClient<Row> = {
		filter: expr => expr,
		collection: () => ({
			getList: async page => {
				const items = await read()
				return { page, perPage: 7, totalItems: items.length, totalPages: 1, items }
			},
			subscribe: async () => async () => {},
		}),
	}

	const live: Live<Client, ClientFilter> = {
		source: { client, collection: 'clients', map: toClient, connection },
		options,
	}

	const container = { live: { clients: live } } as unknown as Container
	const wrapper = ({ children }: { readonly children: React.ReactNode }) => (
		<ContainerProvider container={container}>{children}</ContainerProvider>
	)

	return { wrapper, options }
}

describe('useClients', () => {
	it('starts loading and then returns the rows mapped to clients', async () => {
		const { wrapper } = setup(async () => [{ id: 'c1', name: 'Acme' }])

		const { result } = renderHook(() => useClients(), { wrapper })

		expect(result.current.status).toBe(Status.Loading)
		await waitFor(() => expect(result.current.status).toBe(Status.Ready))
		expect(result.current.status === Status.Ready && result.current.clients.map(client => client.name)).toEqual([
			'Acme',
		])
	})

	it('hands the filter to the source options', async () => {
		const { wrapper, options } = setup(async () => [])

		renderHook(() => useClients({ search: 'ac' }), { wrapper })

		await waitFor(() => expect(options).toHaveBeenCalledWith({ search: 'ac' }))
	})

	it('asks for an empty filter when none is given', async () => {
		const { wrapper, options } = setup(async () => [])

		renderHook(() => useClients(), { wrapper })

		await waitFor(() => expect(options).toHaveBeenCalledWith({}))
	})

	it('reports a failed read with its message', async () => {
		const { wrapper } = setup(async () => {
			throw new Error('boom')
		})

		const { result } = renderHook(() => useClients(), { wrapper })

		await waitFor(() => expect(result.current.status).toBe(Status.Failed))
		expect(result.current.status === Status.Failed && result.current.message).toContain('boom')
	})
})
