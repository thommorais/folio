import type PocketBase from 'pocketbase'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createFolioSyncAdapter } from './folio-sync.adapter'

const PAGE = 'rumpus.journ.app/settings'
const anchor = { xpath: '/html/body/p', page: PAGE, offsetRatio: { x: 0.5, y: 0.5 } }
const wireAnchor = { ...anchor, page: '/settings' }

const threadView = {
	id: 'thread-uuid',
	host: 'rumpus.journ.app',
	anchor: wireAnchor,
	messages: [{ id: 'msg-uuid', author: 'user1', content: 'hello', timestamp: 1000 }],
	resolved: false,
	status: 'open',
	author: 'user1',
	createdAt: 1000,
}

const docView = {
	id: 'doc-uuid',
	host: 'rumpus.journ.app',
	anchor: wireAnchor,
	author: 'user1',
	content: 'a doc',
	corrections: [{ id: 'corr-uuid', author: '', content: 'fix', timestamp: 1000, status: 'pending' }],
	status: 'open',
	createdAt: 1000,
}

type Collection = {
	subscribe: ReturnType<typeof vi.fn>
	unsubscribe: ReturnType<typeof vi.fn>
}

const fakeClient = (page: unknown = { threads: [threadView], docs: [docView] }, signedIn = true) => {
	const collections: Record<string, Collection> = {}
	const collection = (name: string) => {
		collections[name] ??= { subscribe: vi.fn(async () => () => {}), unsubscribe: vi.fn(async () => {}) }
		return collections[name]
	}
	const send = vi.fn(async (_path: string, options: { method: string }) => (options.method === 'GET' ? page : {}))
	const client = {
		send,
		collection,
		filter: (expr: string, params: Record<string, string>) => `${expr}|${JSON.stringify(params)}`,
		authStore: { isValid: signedIn },
	}

	return { client: client as unknown as PocketBase, send, collections }
}

const adapter = (client: PocketBase, onRemoteChange?: (s: never) => void) =>
	createFolioSyncAdapter({ client, onRemoteChange: onRemoteChange as never })

describe('load', () => {
	it('keeps the requested port when Folio returns the normalized hostname', async () => {
		const { client } = fakeClient({
			threads: [{ ...threadView, host: 'localhost' }],
			docs: [{ ...docView, host: 'localhost' }],
		})
		const snapshot = await adapter(client).load('localhost:3000/settings')

		expect(snapshot.threads[0]?.anchor.page).toBe('localhost:3000/settings')
		expect(snapshot.docs[0]?.anchor.page).toBe('localhost:3000/settings')
	})

	it('asks for the host and the path apart', async () => {
		const { client, send } = fakeClient()
		await adapter(client).load(PAGE)

		expect(send).toHaveBeenCalledWith('/api/folio/feedback', {
			method: 'GET',
			query: { host: 'rumpus.journ.app', page: '/settings' },
		})
	})

	it('puts the host back on each anchor page', async () => {
		const { client } = fakeClient()
		const snapshot = await adapter(client).load(PAGE)

		expect(snapshot.threads).toEqual([
			{
				id: 'thread-uuid',
				anchor,
				messages: [{ id: 'msg-uuid', author: 'user1', content: 'hello', timestamp: 1000 }],
				resolved: false,
				createdAt: 1000,
			},
		])
		expect(snapshot.docs).toEqual([
			{
				id: 'doc-uuid',
				anchor,
				author: 'user1',
				content: 'a doc',
				corrections: [{ id: 'corr-uuid', author: null, content: 'fix', status: 'pending', timestamp: 1000 }],
				createdAt: 1000,
			},
		])
	})

	it('reads the root path of a bare host as /', async () => {
		const { client, send } = fakeClient()
		await adapter(client).load('rumpus.journ.app')

		expect(send).toHaveBeenCalledWith('/api/folio/feedback', {
			method: 'GET',
			query: { host: 'rumpus.journ.app', page: '/' },
		})
	})

	it('skips the request and returns nothing before sign-in', async () => {
		const { client, send } = fakeClient(undefined, false)
		const snapshot = await adapter(client).load(PAGE)

		expect(send).not.toHaveBeenCalled()
		expect(snapshot).toEqual({ threads: [], docs: [] })
	})

	it('drops a thread with no messages', async () => {
		const { client } = fakeClient({ threads: [{ ...threadView, messages: [] }], docs: [] })
		const snapshot = await adapter(client).load(PAGE)

		expect(snapshot.threads).toHaveLength(0)
	})
})

describe('writes', () => {
	const message = { id: 'msg-2', author: 'user1', content: 'reply', timestamp: 2000 }
	const correction = { id: 'corr-2', author: 'user1', content: 'typo', status: 'pending' as const, timestamp: 2000 }

	it('creates a thread with its opening message in one call', async () => {
		const { client, send } = fakeClient()
		await adapter(client).createThread?.({
			id: 'thread-uuid',
			anchor,
			messages: [message],
			resolved: false,
			createdAt: 1000,
		})

		expect(send).toHaveBeenCalledWith('/api/folio/feedback/threads', {
			method: 'POST',
			body: {
				id: 'thread-uuid',
				host: 'rumpus.journ.app',
				anchor: wireAnchor,
				createdAt: 1000,
				messages: [{ id: 'msg-2', content: 'reply', timestamp: 2000 }],
			},
		})
	})

	it.each([
		[
			'setThreadResolved',
			['thread-uuid', true],
			'PATCH',
			'/api/folio/feedback/threads/thread-uuid',
			{ resolved: true },
		],
		['moveThread', ['thread-uuid', anchor], 'PATCH', '/api/folio/feedback/threads/thread-uuid', { anchor: wireAnchor }],
		['deleteThread', ['thread-uuid'], 'DELETE', '/api/folio/feedback/threads/thread-uuid', undefined],
		[
			'createMessage',
			['thread-uuid', message],
			'POST',
			'/api/folio/feedback/threads/thread-uuid/messages',
			{ id: 'msg-2', content: 'reply', timestamp: 2000 },
		],
		[
			'deleteMessage',
			['thread-uuid', 'msg-2'],
			'DELETE',
			'/api/folio/feedback/threads/thread-uuid/messages/msg-2',
			undefined,
		],
		['moveDoc', ['doc-uuid', anchor], 'PATCH', '/api/folio/feedback/docs/doc-uuid', { anchor: wireAnchor }],
		['deleteDoc', ['doc-uuid'], 'DELETE', '/api/folio/feedback/docs/doc-uuid', undefined],
		[
			'createCorrection',
			['doc-uuid', correction],
			'POST',
			'/api/folio/feedback/docs/doc-uuid/corrections',
			{ id: 'corr-2', content: 'typo', timestamp: 2000 },
		],
		[
			'setCorrectionStatus',
			['doc-uuid', 'corr-2', 'accepted'],
			'PATCH',
			'/api/folio/feedback/docs/doc-uuid/corrections/corr-2',
			{ status: 'accepted' },
		],
		[
			'deleteCorrection',
			['doc-uuid', 'corr-2'],
			'DELETE',
			'/api/folio/feedback/docs/doc-uuid/corrections/corr-2',
			undefined,
		],
	] as const)('%s sends %s %s', async (operation, args, method, path, body) => {
		const { client, send } = fakeClient()
		const sync = adapter(client) as unknown as Record<string, (...a: unknown[]) => Promise<void>>
		await sync[operation]?.(...args)

		expect(send).toHaveBeenCalledWith(path, body === undefined ? { method } : { method, body })
	})

	it('creates a doc on the split host and path', async () => {
		const { client, send } = fakeClient()
		await adapter(client).createDoc?.({
			id: 'doc-uuid',
			anchor,
			author: 'user1',
			content: 'a doc',
			corrections: [],
			createdAt: 1000,
		})

		expect(send).toHaveBeenCalledWith('/api/folio/feedback/docs', {
			method: 'POST',
			body: { id: 'doc-uuid', host: 'rumpus.journ.app', anchor: wireAnchor, content: 'a doc', createdAt: 1000 },
		})
	})

	it('escapes ids in the path', async () => {
		const { client, send } = fakeClient()
		await adapter(client).deleteThread?.('a/b')

		expect(send).toHaveBeenCalledWith('/api/folio/feedback/threads/a%2Fb', { method: 'DELETE' })
	})
})

describe('watch', () => {
	beforeEach(() => vi.useFakeTimers())
	afterEach(() => vi.useRealTimers())

	it('subscribes to the folio collections for this host and path only', async () => {
		const { client, collections } = fakeClient()
		await adapter(client).watch(PAGE)

		const params = '{"host":"rumpus.journ.app","page":"/settings"}'
		expect(collections.journ_feedback_threads?.subscribe).toHaveBeenCalledWith('*', expect.any(Function), {
			filter: `host = {:host} && page = {:page}|${params}`,
		})
		expect(collections.journ_feedback_docs?.subscribe).toHaveBeenCalledWith('*', expect.any(Function), {
			filter: `host = {:host} && page = {:page}|${params}`,
		})
		expect(collections.journ_feedback_messages?.subscribe).toHaveBeenCalledWith('*', expect.any(Function), {
			filter: `thread.host = {:host} && thread.page = {:page}|${params}`,
		})
		expect(collections.journ_feedback_corrections?.subscribe).toHaveBeenCalledWith('*', expect.any(Function), {
			filter: `doc.host = {:host} && doc.page = {:page}|${params}`,
		})
	})

	it('coalesces a burst of events into one reload', async () => {
		const { client, send, collections } = fakeClient()
		const onRemoteChange = vi.fn()
		await adapter(client, onRemoteChange).watch(PAGE)
		const push = collections.journ_feedback_threads?.subscribe.mock.calls[0]?.[1] as () => void

		push()
		push()
		push()
		await vi.advanceTimersByTimeAsync(100)

		expect(send).toHaveBeenCalledTimes(1)
		expect(onRemoteChange).toHaveBeenCalledTimes(1)
	})

	it('stops pushing after unwatch', async () => {
		const { client, collections } = fakeClient()
		const onRemoteChange = vi.fn()
		const sync = adapter(client, onRemoteChange)
		await sync.watch(PAGE)
		const push = collections.journ_feedback_threads?.subscribe.mock.calls[0]?.[1] as () => void

		push()
		await sync.unwatch()
		await vi.advanceTimersByTimeAsync(100)

		expect(onRemoteChange).not.toHaveBeenCalled()
		for (const c of Object.values(collections)) expect(c.unsubscribe).toHaveBeenCalledWith('*')
	})
})
