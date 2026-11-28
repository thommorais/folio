// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createInitialPreferences } from '../../domain/value-objects/preferences.vo'
import type { LoadedData, StoragePort } from '../ports/storage.port'
import { createWidgetStateManager } from './widget-state.manager'

const emptyLoad = (): LoadedData => ({
	threads: [],
	docs: [],
	preferences: createInitialPreferences(),
	hasStoredPosition: false,
})

const deps = (store: { load: ReturnType<typeof vi.fn>; save: ReturnType<typeof vi.fn> }) => ({
	storage: store as unknown as StoragePort,
	anchors: {
		describe: () => ({ xpath: '/html/body/p', offsetRatio: { x: 0.5, y: 0.5 } }),
		locate: () => ({ x: 10, y: 20, exact: true }),
	},
	ids: { next: () => 'id-1' },
	clock: { now: () => 1000 },
	page: { current: () => 'host/x' },
	sync: null,
})

let store: { load: ReturnType<typeof vi.fn>; save: ReturnType<typeof vi.fn> }

beforeEach(() => {
	store = { load: vi.fn(emptyLoad), save: vi.fn() }
})

describe('applyDirectory', () => {
	it('puts the resolved names into state', () => {
		const manager = createWidgetStateManager(deps(store))
		manager.initialize('key')

		manager.applyDirectory([
			{ id: 'u1', name: 'Thom' },
			{ id: 'u2', name: 'Ada' },
		])

		expect(manager.getState().directory.get('u1')).toBe('Thom')
		expect(manager.getState().directory.get('u2')).toBe('Ada')
	})

	it('notifies subscribers so names repaint', () => {
		const manager = createWidgetStateManager(deps(store))
		manager.initialize('key')

		const listener = vi.fn()
		manager.subscribe(listener)
		listener.mockClear()

		manager.applyDirectory([{ id: 'u1', name: 'Thom' }])

		expect(listener).toHaveBeenCalledTimes(1)
	})

	it('leaves transient UI state alone', () => {
		const manager = createWidgetStateManager(deps(store))
		manager.initialize('key')
		manager.toggleOpen()

		manager.applyDirectory([{ id: 'u1', name: 'Thom' }])

		expect(manager.getState().isOpen).toBe(true)
	})

	it('replaces the previous directory rather than merging stale names', () => {
		const manager = createWidgetStateManager(deps(store))
		manager.initialize('key')

		manager.applyDirectory([{ id: 'u1', name: 'Old Name' }])
		manager.applyDirectory([{ id: 'u1', name: 'New Name' }])

		expect(manager.getState().directory.get('u1')).toBe('New Name')
		expect(manager.getState().directory.size).toBe(1)
	})
})
