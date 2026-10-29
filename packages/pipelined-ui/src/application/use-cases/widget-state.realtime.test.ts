// @vitest-environment jsdom
import type { Mock } from 'vitest'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createInitialPreferences } from '../../domain/value-objects/preferences.vo'
import type { LoadedData, StoragePort } from '../ports/storage.port'
import type { SyncPort, SyncSnapshot } from '../ports/sync.port'
import { createWidgetStateManager } from './widget-state.manager'

const emptyLoad = (): LoadedData => ({
	threads: [],
	docs: [],
	preferences: createInitialPreferences(),
	hasStoredPosition: false,
})

const thread = (id: string, content: string) => ({
	id,
	anchor: { xpath: '/html/body/p', page: '/home', offsetRatio: { x: 0.5, y: 0.5 } },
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
	page: { current: () => '/home' },
	sync,
})

let store: MockStorage

beforeEach(() => {
	store = { load: vi.fn(emptyLoad), save: vi.fn() }
})

describe('applySnapshot', () => {
	it('replaces threads and docs with the incoming snapshot', () => {
		const manager = createWidgetStateManager(deps({ load: async () => ({ threads: [], docs: [] }) }, store))
		manager.initialize('key')

		manager.applySnapshot({ threads: [thread('t1', 'from another tab')], docs: [] })

		expect(manager.getState().threads).toHaveLength(1)
		expect(manager.getState().threads[0]?.messages[0]?.content).toBe('from another tab')
	})

	it('notifies subscribers so the widget re-renders', () => {
		const manager = createWidgetStateManager(deps({ load: async () => ({ threads: [], docs: [] }) }, store))
		manager.initialize('key')

		const listener = vi.fn()
		manager.subscribe(listener)
		listener.mockClear()

		manager.applySnapshot({ threads: [thread('t1', 'hello')], docs: [] })

		expect(listener).toHaveBeenCalledTimes(1)
	})

	it('keeps the local preferences when the snapshot omits them', () => {
		const manager = createWidgetStateManager(deps({ load: async () => ({ threads: [], docs: [] }) }, store))
		manager.initialize('key', 'top-left')

		manager.applySnapshot({ threads: [], docs: [] })

		expect(manager.getState().preferences.position).toBe('top-left')
	})

	it('leaves transient UI state untouched so a remote update cannot close the panel', () => {
		const manager = createWidgetStateManager(deps({ load: async () => ({ threads: [], docs: [] }) }, store))
		manager.initialize('key')
		manager.toggleOpen()

		manager.applySnapshot({ threads: [thread('t1', 'hello')], docs: [] })

		expect(manager.getState().isOpen).toBe(true)
	})

	it('does not write to local storage while a sync port owns the data', () => {
		const manager = createWidgetStateManager(deps({ load: async () => ({ threads: [], docs: [] }) }, store))
		manager.initialize('key')
		store.save.mockClear()

		manager.applySnapshot({ threads: [thread('t1', 'hello')], docs: [] } as SyncSnapshot)

		expect(store.save).not.toHaveBeenCalled()
	})
})
