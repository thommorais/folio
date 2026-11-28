// @vitest-environment jsdom
import type { Mock } from 'vitest'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createInitialPreferences } from '../../domain/value-objects/preferences.vo'
import type { LoadedData, StoragePort } from '../ports/storage.port'
import type { SyncPort } from '../ports/sync.port'
import { createWidgetStateManager } from './widget-state.manager'

const emptyLoad = (): LoadedData => ({
	threads: [],
	docs: [],
	preferences: createInitialPreferences(),
	hasStoredPosition: false,
})

const thread = (id: string, content: string) => ({
	id,
	anchor: { xpath: '/html/body/p', page: 'stg.welligence.com/home', offsetRatio: { x: 0.5, y: 0.5 } },
	messages: [{ id: `${id}-m1`, author: 'Ada', content, timestamp: 1000 }],
	resolved: false,
	createdAt: 1000,
})

type MockStorage = { load: Mock; save: Mock }

const deps = (sync: SyncPort | null, store: MockStorage) => ({
	storage: store as unknown as StoragePort,
	anchors: {
		describe: () => ({ xpath: '/html/body/p', offsetRatio: { x: 0.5, y: 0.5 } }),
		locate: () => ({ x: 10, y: 20, exact: true }),
	},
	ids: { next: () => 'id-1' },
	clock: { now: () => 1000 },
	page: { current: () => 'stg.welligence.com/home' },
	sync,
})

let store: MockStorage

beforeEach(() => {
	store = { load: vi.fn(emptyLoad), save: vi.fn() }
})

describe('reload', () => {
	it('refetches from the sync port and applies what comes back', async () => {
		// An unauthenticated first load returns nothing, which is what happens when
		// initialize() runs before the user has signed in.
		const load = vi
			.fn()
			.mockResolvedValueOnce({ threads: [], docs: [] })
			.mockResolvedValueOnce({ threads: [thread('t1', 'visible once authorised')], docs: [] })

		const manager = createWidgetStateManager(deps({ load }, store))
		manager.initialize('key')
		await vi.waitFor(() => expect(load).toHaveBeenCalledTimes(1))

		expect(manager.getState().threads).toHaveLength(0)

		await manager.reload()

		expect(load).toHaveBeenCalledTimes(2)
		expect(manager.getState().threads).toHaveLength(1)
	})

	it('asks for the current page each time', async () => {
		const load = vi.fn(async () => ({ threads: [], docs: [] }))
		const manager = createWidgetStateManager(deps({ load }, store))
		manager.initialize('key')

		await manager.reload()

		expect(load).toHaveBeenLastCalledWith('stg.welligence.com/home')
	})

	it('leaves state alone when there is no sync port', async () => {
		const manager = createWidgetStateManager(deps(null, store))
		manager.initialize('key')

		await expect(manager.reload()).resolves.toBeUndefined()
		expect(manager.getState().threads).toHaveLength(0)
	})

	it('keeps transient UI state across a reload', async () => {
		const load = vi.fn(async () => ({ threads: [thread('t1', 'x')], docs: [] }))
		const manager = createWidgetStateManager(deps({ load }, store))
		manager.initialize('key')
		manager.toggleOpen()

		await manager.reload()

		expect(manager.getState().isOpen).toBe(true)
	})
})
