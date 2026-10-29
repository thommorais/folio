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

type MockStorage = { load: Mock; save: Mock }

const storage = (): MockStorage => ({
	load: vi.fn(emptyLoad),
	save: vi.fn(),
})

const deps = (sync: SyncPort | null, store: MockStorage) => ({
	storage: store as unknown as StoragePort,
	anchors: {
		describe: () => ({ xpath: '/html/body/p', offsetRatio: { x: 0.5, y: 0.5 } }),
		locate: () => ({ x: 10, y: 20, exact: true }),
	},
	ids: {
		next: (() => {
			let n = 0
			return () => `id-${++n}`
		})(),
	},
	clock: { now: () => 1000 },
	page: { current: () => '/home' },
	sync,
})

const placeAndCompose = (manager: ReturnType<typeof createWidgetStateManager>) => {
	manager.armPlacement('thread')
	manager.placeAt(document.createElement('p'), 5, 5)
}

describe('state manager with a sync port', () => {
	let port: Record<string, Mock> & SyncPort

	beforeEach(() => {
		port = {
			load: vi.fn(async () => ({ threads: [], docs: [] })),
			createThread: vi.fn(async () => {}),
			createMessage: vi.fn(async () => {}),
			deleteThread: vi.fn(async () => {}),
			setThreadResolved: vi.fn(async () => {}),
			savePreferences: vi.fn(async () => {}),
			onError: vi.fn(),
		} as unknown as Record<string, Mock> & SyncPort
	})

	it('loads from the remote instead of local storage', async () => {
		const manager = createWidgetStateManager(deps(port, storage()))
		manager.initialize('key')

		await vi.waitFor(() => expect(port.load).toHaveBeenCalledWith('/home'))
	})

	it('does not write to localStorage when a sync port is present', () => {
		const store = storage()
		const manager = createWidgetStateManager(deps(port, store))
		manager.initialize('key')

		placeAndCompose(manager)
		manager.startThread('Thom', 'hello')

		expect(store.save).not.toHaveBeenCalled()
	})

	it('pushes a created thread to the remote', async () => {
		const manager = createWidgetStateManager(deps(port, storage()))
		manager.initialize('key')

		placeAndCompose(manager)
		manager.startThread('Thom', 'hello')

		await vi.waitFor(() => expect(port.createThread).toHaveBeenCalledOnce())
		const [thread] = (port.createThread as Mock).mock.calls[0] as [{ messages: unknown[] }]
		expect(thread.messages).toHaveLength(1)
	})

	it('pushes a reply as a message, not a whole thread', async () => {
		const manager = createWidgetStateManager(deps(port, storage()))
		manager.initialize('key')

		placeAndCompose(manager)
		manager.startThread('Thom', 'hello')
		const [created] = (port.createThread as Mock).mock.calls[0] as [{ id: string }]
		manager.replyToThread(created.id, 'Thom', 'again')

		await vi.waitFor(() => expect(port.createMessage).toHaveBeenCalledOnce())
		expect((port.createMessage as Mock).mock.calls[0]?.[0]).toBe(created.id)
	})

	it('pushes resolved state with the new value', async () => {
		const manager = createWidgetStateManager(deps(port, storage()))
		manager.initialize('key')

		placeAndCompose(manager)
		manager.startThread('Thom', 'hello')
		const [created] = (port.createThread as Mock).mock.calls[0] as [{ id: string }]
		manager.toggleResolved(created.id)

		await vi.waitFor(() => expect(port.setThreadResolved).toHaveBeenCalledWith(created.id, true))
	})

	it('pushes a preference change', async () => {
		const manager = createWidgetStateManager(deps(port, storage()))
		manager.initialize('key')
		manager.setPosition('top-left')

		await vi.waitFor(() =>
			expect(port.savePreferences).toHaveBeenCalledWith(expect.objectContaining({ position: 'top-left' })),
		)
	})

	it('keeps working locally when a remote write fails', async () => {
		port.createThread = vi.fn(async () => {
			throw new Error('offline')
		})

		const manager = createWidgetStateManager(deps(port, storage()))
		manager.initialize('key')

		placeAndCompose(manager)
		manager.startThread('Thom', 'hello')

		expect(manager.getState().threads).toHaveLength(1)
		await vi.waitFor(() => expect(port.onError).toHaveBeenCalledWith(expect.any(Error), 'createThread'))
	})
})

describe('state manager without a sync port', () => {
	it('still persists to localStorage', () => {
		const store = storage()
		const manager = createWidgetStateManager(deps(null, store))
		manager.initialize('key')
		manager.setPosition('top-right')

		expect(store.save).toHaveBeenCalled()
	})
})
