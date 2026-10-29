import type PocketBase from 'pocketbase'
import { describe, expect, it, vi } from 'vitest'
import { createPocketBaseSyncAdapter } from './pocketbase-sync.adapter'

const PAGE = 'stg.welligence.com/home'
const anchor = { xpath: '/html/body/p', page: PAGE, offsetRatio: { x: 0.5, y: 0.5 } }

const threadRecord = {
	id: 'pbthread000001',
	widgetId: '550e8400-e29b-41d4-a716-446655440000',
	page: PAGE,
	anchor,
	resolved: false,
	createdAt: 1000,
}

const messageRecord = {
	id: 'pbmsg00000001',
	widgetId: 'msg-uuid-1',
	thread: threadRecord.id,
	author: 'user1',
	content: 'hello',
	timestamp: 1000,
}

const docRecord = {
	id: 'pbdoc0000001',
	widgetId: '660e8400-e29b-41d4-a716-446655440001',
	page: PAGE,
	anchor,
	author: 'user1',
	content: 'a doc',
	createdAt: 1000,
}

const correctionRecord = {
	id: 'pbcorr000001',
	widgetId: 'corr-uuid-1',
	doc: docRecord.id,
	author: 'user2',
	content: 'fix',
	status: 'pending' as const,
	timestamp: 1000,
}

type Collection = {
	getFullList: ReturnType<typeof vi.fn>
	getOne: ReturnType<typeof vi.fn>
	create: ReturnType<typeof vi.fn>
	update: ReturnType<typeof vi.fn>
	delete: ReturnType<typeof vi.fn>
	subscribe: ReturnType<typeof vi.fn>
	unsubscribe: ReturnType<typeof vi.fn>
}

const collection = (list: unknown[], created: unknown): Collection => ({
	getFullList: vi.fn(async () => list),
	getOne: vi.fn(async () => created),
	create: vi.fn(async () => created),
	update: vi.fn(async () => created),
	delete: vi.fn(async () => true),
	subscribe: vi.fn(async () => () => {}),
	unsubscribe: vi.fn(async () => {}),
})

const fakeClient = () => {
	const collections: Record<string, Collection> = {
		threads: collection([threadRecord], threadRecord),
		docs: collection([docRecord], docRecord),
		thread_messages: collection([messageRecord], messageRecord),
		docs_corrections: collection([correctionRecord], correctionRecord),
	}

	const client = {
		collection: (name: string) => collections[name],
		filter: (expr: string, params: Record<string, string>) => `${expr}|${JSON.stringify(params)}`,
		authStore: { record: { id: 'user1' } },
	}

	return { client: client as unknown as PocketBase, collections }
}

const adapter = (client: PocketBase, onRemoteChange?: (s: never) => void) =>
	createPocketBaseSyncAdapter({ baseUrl: 'http://x', client, onRemoteChange: onRemoteChange as never })

describe('load', () => {
	it('groups child rows onto their parents', async () => {
		const { client } = fakeClient()
		const snapshot = await adapter(client).load(PAGE)

		expect(snapshot.threads).toHaveLength(1)
		expect(snapshot.threads[0]?.id).toBe(threadRecord.widgetId)
		expect(snapshot.threads[0]?.messages).toEqual([
			{ id: messageRecord.widgetId, author: 'user1', content: 'hello', timestamp: 1000 },
		])
		expect(snapshot.docs[0]?.corrections).toEqual([
			{ id: correctionRecord.widgetId, author: 'user2', content: 'fix', status: 'pending', timestamp: 1000 },
		])
	})

	it('filters children through the parent relation, since they carry no page', async () => {
		const { client, collections } = fakeClient()
		await adapter(client).load(PAGE)

		expect(collections.thread_messages.getFullList).toHaveBeenCalledWith(
			expect.objectContaining({ filter: `thread.page = {:page}|{"page":"${PAGE}"}` }),
		)
		expect(collections.docs_corrections.getFullList).toHaveBeenCalledWith(
			expect.objectContaining({ filter: `doc.page = {:page}|{"page":"${PAGE}"}` }),
		)
	})

	// PocketBase returns '' for an unset relation, which would pass a string
	// check while meaning "nobody".
	it('maps an empty author relation to null', async () => {
		const { client, collections } = fakeClient()
		collections.thread_messages.getFullList.mockResolvedValueOnce([{ ...messageRecord, author: '' }])

		const snapshot = await adapter(client).load(PAGE)

		expect(snapshot.threads[0]?.messages[0]?.author).toBeNull()
	})

	it('drops a thread whose messages all went away', async () => {
		const { client, collections } = fakeClient()
		collections.thread_messages.getFullList.mockResolvedValueOnce([])

		const snapshot = await adapter(client).load(PAGE)

		expect(snapshot.threads).toHaveLength(0)
	})
})

describe('createMessage', () => {
	it('inserts one row instead of rewriting the thread', async () => {
		const { client, collections } = fakeClient()
		const sync = adapter(client)
		await sync.load(PAGE)

		await sync.createMessage?.(threadRecord.widgetId, {
			id: 'msg-uuid-2',
			author: 'user1',
			content: 'reply',
			timestamp: 2000,
		})

		expect(collections.thread_messages.create).toHaveBeenCalledWith(
			expect.objectContaining({ thread: threadRecord.id, widgetId: 'msg-uuid-2', content: 'reply' }),
		)
		// The lost-update regression: reading the parent first is what allowed
		// two concurrent replies to overwrite each other.
		expect(collections.threads.getOne).not.toHaveBeenCalled()
		expect(collections.thread_messages.getOne).not.toHaveBeenCalled()
	})

	it('does nothing when the parent was never synced', async () => {
		const { client, collections } = fakeClient()
		const sync = adapter(client)

		await sync.createMessage?.('never-synced', { id: 'm', author: null, content: 'x', timestamp: 1 })

		expect(collections.thread_messages.create).not.toHaveBeenCalled()
	})
})

describe('createThread', () => {
	it('creates the thread and its opening message', async () => {
		const { client, collections } = fakeClient()

		await adapter(client).createThread?.({
			id: threadRecord.widgetId,
			anchor,
			messages: [{ id: 'msg-uuid-1', author: 'user1', content: 'hello', timestamp: 1000 }],
			resolved: false,
			createdAt: 1000,
		})

		expect(collections.threads.create).toHaveBeenCalledWith(
			expect.objectContaining({ widgetId: threadRecord.widgetId, host: 'stg.welligence.com' }),
		)
		expect(collections.thread_messages.create).toHaveBeenCalledWith(
			expect.objectContaining({ thread: threadRecord.id, widgetId: 'msg-uuid-1' }),
		)
	})
})

describe('single-row mutations', () => {
	it('updates a correction status by its own record id', async () => {
		const { client, collections } = fakeClient()
		const sync = adapter(client)
		await sync.load(PAGE)

		await sync.setCorrectionStatus?.(docRecord.widgetId, correctionRecord.widgetId, 'accepted')

		expect(collections.docs_corrections.update).toHaveBeenCalledWith(
			correctionRecord.id,
			expect.objectContaining({ status: 'accepted' }),
		)
	})

	it('deletes a message by its own record id', async () => {
		const { client, collections } = fakeClient()
		const sync = adapter(client)
		await sync.load(PAGE)

		await sync.deleteMessage?.(threadRecord.widgetId, messageRecord.widgetId)

		expect(collections.thread_messages.delete).toHaveBeenCalledWith(messageRecord.id)
	})
})

describe('watch', () => {
	it('subscribes to all four collections with server-side filters', async () => {
		const { client, collections } = fakeClient()
		await adapter(client).watch(PAGE)

		for (const name of ['threads', 'docs', 'thread_messages', 'docs_corrections']) {
			expect(collections[name]?.subscribe).toHaveBeenCalledWith(
				'*',
				expect.any(Function),
				expect.objectContaining({ filter: expect.stringContaining(PAGE) }),
			)
		}
	})

	it('coalesces a burst of events into one refetch', async () => {
		vi.useFakeTimers()
		const { client, collections } = fakeClient()
		const onRemoteChange = vi.fn()
		const sync = adapter(client, onRemoteChange)

		await sync.watch(PAGE)
		const handler = collections.threads.subscribe.mock.calls[0]?.[1] as (e: unknown) => void

		handler({ action: 'create', record: threadRecord })
		handler({ action: 'create', record: messageRecord })
		handler({ action: 'create', record: messageRecord })

		await vi.advanceTimersByTimeAsync(200)
		vi.useRealTimers()

		expect(onRemoteChange).toHaveBeenCalledTimes(1)
	})
})
