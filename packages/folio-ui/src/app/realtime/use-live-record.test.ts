import { act, renderHook, waitFor } from '@testing-library/react'
import type { RecordEvent } from '@thom/pb/client'
import { Status } from '@thom/folio-domain/lib/async-status'
import { err, ok, type Result } from '@thom/folio-domain/lib/result'
import { describe, expect, it, vi } from 'vitest'
import { type RecordLive, useLiveRecord } from './use-live-record'

type Row = { readonly id: string; readonly slug: string; readonly title: string }

const row = (id: string, title = id, slug = id): Row => ({ id, slug, title })

type Handler = (event: RecordEvent<Row>) => void

const server = (initial: Row) => {
	let rows: readonly Row[] = [initial]
	let current: Result<Row> = ok(initial)
	const handlers = new Set<Handler>()
	const reconnects = new Set<() => void>()
	const filters: string[] = []
	const closed = vi.fn()

	const live: RecordLive = {
		source: {
			client: {
				filter: (expr, params) => `${expr} ${JSON.stringify(params ?? {})}`,
				collection: () => ({
					getList: async (page, perPage, options) => {
						filters.push(String(options?.filter))
						return { page, perPage, totalItems: rows.length, totalPages: 1, items: rows }
					},
					subscribe: async (_topic, handler) => {
						handlers.add(handler as Handler)
						return async () => {
							handlers.delete(handler as Handler)
							closed()
						}
					},
				}),
			},
			collection: 'rows',
			map: record => record,
			connection: {
				onReconnect: listener => {
					reconnects.add(listener)
					return () => reconnects.delete(listener)
				},
			},
		},
		options: id => ({ filter: { expr: 'id = {:p0}', params: { p0: id } } }),
	}

	return {
		live,
		filters,
		closed,
		subscribed: () => handlers.size,
		load: vi.fn(async () => current),
		setLoad: (next: Result<Row>) => {
			current = next
		},
		serve: (next: readonly Row[]) => {
			rows = next
		},
		emit: (action: string, record: Row) =>
			act(async () => {
				for (const handler of handlers) handler({ action, record })
			}),
		reconnect: () =>
			act(async () => {
				for (const listener of reconnects) listener()
			}),
	}
}

describe('useLiveRecord', () => {
	it('loads the record', async () => {
		const io = server(row('a'))

		const { result } = renderHook(() => useLiveRecord({ load: io.load, live: io.live, deps: ['a'] }))

		await waitFor(() => expect(result.current).toEqual({ status: Status.Ready, data: row('a') }))
	})

	it('watches the id the load returned, not what it was asked for', async () => {
		const io = server(row('real-id', 'Title', 'the-slug'))

		renderHook(() => useLiveRecord({ load: io.load, live: io.live, deps: ['the-slug'] }))

		await waitFor(() => expect(io.filters.length).toBeGreaterThan(0))
		expect(io.filters[0]).toContain('real-id')
	})

	it('swaps in an update wholesale', async () => {
		const io = server(row('a'))

		const { result } = renderHook(() => useLiveRecord({ load: io.load, live: io.live, deps: ['a'] }))
		await waitFor(() => expect(result.current.status).toBe(Status.Ready))

		io.serve([row('a', 'renamed')])
		await io.emit('update', row('a', 'renamed'))

		await waitFor(() => expect(result.current).toEqual({ status: Status.Ready, data: row('a', 'renamed') }))
	})

	it('goes to gone when the row is no longer there, keeping only the title', async () => {
		const io = server(row('a', 'Fix the nav'))

		const { result } = renderHook(() => useLiveRecord({ load: io.load, live: io.live, deps: ['a'] }))
		await waitFor(() => expect(result.current.status).toBe(Status.Ready))

		io.serve([])
		await io.emit('delete', row('a', 'Fix the nav'))

		await waitFor(() => expect(result.current).toEqual({ status: Status.Gone, title: 'Fix the nav' }))
	})

	it('names a gone record through titleOf when it has no title', async () => {
		type Named = { readonly id: string; readonly name: string }
		const io = server(row('a'))
		
		const { result } = renderHook(() =>
			useLiveRecord<Named>({
				load: async () => ok({ id: 'a', name: 'Acme' }),
				live: io.live,
				reload: async () => ok({ id: 'a', name: 'Acme' }),
				titleOf: record => record.name,
				deps: ['a'],
			}),
		)
		await waitFor(() => expect(result.current.status).toBe(Status.Ready))

		io.serve([])
		await io.emit('delete', row('a'))

		await waitFor(() => expect(result.current).toEqual({ status: Status.Gone, title: 'Acme' }))
	})

	it('reports a load failure', async () => {
		const io = server(row('a'))
		io.setLoad(err(new Error('not found')))

		const { result } = renderHook(() => useLiveRecord({ load: io.load, live: io.live, deps: ['a'] }))

		await waitFor(() => expect(result.current).toEqual({ status: Status.Failed, message: 'not found' }))
	})

	it('takes what the server has once the watch opens, closing the load race', async () => {
		const io = server(row('a', 'old'))
		io.serve([row('a', 'changed between load and watch')])

		const { result } = renderHook(() => useLiveRecord({ load: io.load, live: io.live, deps: ['a'] }))

		await waitFor(() =>
			expect(result.current).toEqual({ status: Status.Ready, data: row('a', 'changed between load and watch') }),
		)
	})

	it('reads again on reconnect', async () => {
		const io = server(row('a'))

		const { result } = renderHook(() => useLiveRecord({ load: io.load, live: io.live, deps: ['a'] }))
		await waitFor(() => expect(result.current.status).toBe(Status.Ready))

		io.serve([row('a', 'changed while away')])
		await io.reconnect()

		await waitFor(() => expect(result.current).toEqual({ status: Status.Ready, data: row('a', 'changed while away') }))
	})

	it('reloads through the given function when the row alone is not the record', async () => {
		const io = server(row('a'))
		const reload = vi.fn(async () => ok(row('a', 'hydrated')))

		const { result } = renderHook(() => useLiveRecord({ load: io.load, live: io.live, reload, deps: ['a'] }))

		await waitFor(() => expect(result.current).toEqual({ status: Status.Ready, data: row('a', 'hydrated') }))
		expect(reload).toHaveBeenCalledWith('a')
	})

	it('stays gone rather than being revived by a late update', async () => {
		const io = server(row('a', 'Doomed'))

		const { result } = renderHook(() => useLiveRecord({ load: io.load, live: io.live, deps: ['a'] }))
		await waitFor(() => expect(result.current.status).toBe(Status.Ready))

		io.serve([])
		await io.emit('delete', row('a'))
		await waitFor(() => expect(result.current.status).toBe(Status.Gone))

		io.serve([row('a', 'zombie')])
		await io.emit('update', row('a', 'zombie'))

		expect(result.current).toEqual({ status: Status.Gone, title: 'Doomed' })
	})

	it('names the record by its latest title when it is deleted after a rename', async () => {
		const io = server(row('a', 'Original'))

		const { result } = renderHook(() => useLiveRecord({ load: io.load, live: io.live, deps: ['a'] }))
		await waitFor(() => expect(result.current.status).toBe(Status.Ready))

		io.serve([row('a', 'Renamed')])
		await io.emit('update', row('a', 'Renamed'))
		await waitFor(() => expect(result.current).toEqual({ status: Status.Ready, data: row('a', 'Renamed') }))

		io.serve([])
		await io.emit('delete', row('a', 'Renamed'))

		await waitFor(() => expect(result.current).toEqual({ status: Status.Gone, title: 'Renamed' }))
	})

	it('stays idle and loads nothing when there is no record to load', async () => {
		const io = server(row('a'))

		const { result } = renderHook(() => useLiveRecord({ load: io.load, live: io.live, deps: ['a'], skip: true }))

		expect(result.current).toEqual({ status: Status.Idle })
		expect(io.load).not.toHaveBeenCalled()
		expect(io.subscribed()).toBe(0)
	})

	it('stops watching on unmount', async () => {
		const io = server(row('a'))

		const { result, unmount } = renderHook(() => useLiveRecord({ load: io.load, live: io.live, deps: ['a'] }))
		await waitFor(() => expect(result.current.status).toBe(Status.Ready))
		await waitFor(() => expect(io.subscribed()).toBe(1))

		unmount()

		await waitFor(() => expect(io.closed).toHaveBeenCalledTimes(1))
	})
})
