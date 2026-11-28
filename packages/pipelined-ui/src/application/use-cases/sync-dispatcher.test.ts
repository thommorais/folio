import { describe, expect, it, vi } from 'vitest'
import type { SyncPort } from '../ports/sync.port'
import { createSyncDispatcher } from './sync-dispatcher'

const port = (overrides: Partial<SyncPort> = {}): SyncPort => ({
	load: vi.fn(async () => ({ threads: [], docs: [] })),
	...overrides,
})

describe('createSyncDispatcher', () => {
	it('forwards a call to the matching port method', async () => {
		const createThread = vi.fn(async () => {})
		const dispatcher = createSyncDispatcher(port({ createThread }))

		await dispatcher.dispatch('createThread', sync => sync.createThread?.({ id: 't1' } as never))

		expect(createThread).toHaveBeenCalledOnce()
	})

	it('is a no-op when the port does not implement the operation', async () => {
		const dispatcher = createSyncDispatcher(port())

		await expect(
			dispatcher.dispatch('createThread', sync => sync.createThread?.({ id: 't1' } as never)),
		).resolves.toBeUndefined()
	})

	it('reports a rejection through onError instead of throwing', async () => {
		const onError = vi.fn()
		const failure = new Error('network down')
		const dispatcher = createSyncDispatcher(
			port({
				createThread: vi.fn(async () => {
					throw failure
				}),
				onError,
			}),
		)

		await expect(
			dispatcher.dispatch('createThread', sync => sync.createThread?.({ id: 't1' } as never)),
		).resolves.toBeUndefined()
		expect(onError).toHaveBeenCalledWith(failure, 'createThread')
	})

	it('swallows the rejection when no onError is supplied', async () => {
		const dispatcher = createSyncDispatcher(
			port({
				createThread: vi.fn(async () => {
					throw new Error('boom')
				}),
			}),
		)

		await expect(
			dispatcher.dispatch('createThread', sync => sync.createThread?.({ id: 't1' } as never)),
		).resolves.toBeUndefined()
	})

	it('never lets a throwing onError escape', async () => {
		const dispatcher = createSyncDispatcher(
			port({
				createThread: vi.fn(async () => {
					throw new Error('boom')
				}),
				onError: () => {
					throw new Error('reporter exploded')
				},
			}),
		)

		await expect(
			dispatcher.dispatch('createThread', sync => sync.createThread?.({ id: 't1' } as never)),
		).resolves.toBeUndefined()
	})

	it('exposes whether a sync port is configured at all', () => {
		expect(createSyncDispatcher(port()).enabled).toBe(true)
		expect(createSyncDispatcher(null).enabled).toBe(false)
	})

	it('resolves load through the port', async () => {
		const snapshot = { threads: [], docs: [] }
		const load = vi.fn(async () => snapshot)

		await expect(createSyncDispatcher(port({ load })).load('/home')).resolves.toBe(snapshot)
		expect(load).toHaveBeenCalledWith('/home')
	})

	it('returns null from load when there is no port', async () => {
		await expect(createSyncDispatcher(null).load('/home')).resolves.toBeNull()
	})

	it('reports a failing load through onError and resolves null', async () => {
		const onError = vi.fn()
		const dispatcher = createSyncDispatcher(
			port({
				load: vi.fn(async () => {
					throw new Error('offline')
				}),
				onError,
			}),
		)

		await expect(dispatcher.load('/home')).resolves.toBeNull()
		expect(onError).toHaveBeenCalledWith(expect.any(Error), 'load')
	})
})
