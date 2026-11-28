import PocketBase, { type RecordModel, type RecordSubscription } from 'pocketbase'
import type { SyncPort, SyncSnapshot } from '../../application/ports/sync.port'
import type { Correction, CorrectionId, CorrectionStatus } from '../../domain/entities/correction.entity'
import type { Doc, DocId } from '../../domain/entities/doc.entity'
import type { MessageId, ThreadMessage } from '../../domain/entities/message.entity'
import type { Thread, ThreadId } from '../../domain/entities/thread.entity'
import type { AuthorId } from '../../domain/value-objects/author.vo'
import type { PinAnchor } from '../../domain/value-objects/pin-anchor.vo'

const THREADS = 'threads'
const DOCS = 'docs'
const MESSAGES = 'thread_messages'
const CORRECTIONS = 'docs_corrections'

/** Realtime bursts arrive as several events; coalesce them into one refetch. */
const PUBLISH_DEBOUNCE_MS = 100

/**
 * A page is `host/path`, and the server resolves the owning team from the host,
 * so it is sent alongside. Anything before the first slash is the host.
 */
const hostOf = (page: string): string => page.split('/')[0]?.toLowerCase() ?? ''

/**
 * PocketBase returns an empty string, not null, for an unset relation — and ''
 * would pass a `typeof === 'string'` check while meaning "nobody". Normalize
 * once, here at the boundary.
 */
const nullableId = (value: string | undefined): AuthorId | null => (value ? value : null)

/**
 * Widget ids are UUIDs and PocketBase caps its own ids at 15 characters, so the
 * domain id lives in `widgetId` and each record's real id is kept in a lookup.
 */
type IdIndex = Map<string, string>

type ThreadRecord = RecordModel & {
	widgetId: string
	page: string
	anchor: PinAnchor
	resolved: boolean
	createdAt: number
}

type DocRecord = RecordModel & {
	widgetId: string
	page: string
	anchor: PinAnchor
	author: string
	content: string
	createdAt: number
}

type MessageRecord = RecordModel & {
	widgetId: string
	thread: string
	author: string
	content: string
	timestamp: number
}

type CorrectionRecord = RecordModel & {
	widgetId: string
	doc: string
	author: string
	content: string
	status: CorrectionStatus
	timestamp: number
}

type PocketBaseSyncConfig = {
	/** Base URL of the PocketBase instance, e.g. `http://127.0.0.1:8090`. */
	readonly baseUrl: string
	/** Called whenever another client changes this page's data. */
	readonly onRemoteChange?: (snapshot: SyncSnapshot) => void
	/** Reuses an authenticated client so writes carry the signed-in user. */
	readonly client?: PocketBase
}

type PocketBaseSync = SyncPort & {
	/** Starts realtime subscriptions for one page. */
	watch: (page: string) => Promise<void>
	/** Drops the subscriptions; safe to call when never watched. */
	unwatch: () => Promise<void>
}

const toMessage = (record: MessageRecord): ThreadMessage => ({
	id: record.widgetId,
	author: nullableId(record.author),
	content: record.content,
	timestamp: record.timestamp,
})

const toCorrection = (record: CorrectionRecord): Correction => ({
	id: record.widgetId,
	author: nullableId(record.author),
	content: record.content,
	status: record.status,
	timestamp: record.timestamp,
})

const toThread = (record: ThreadRecord, messages: ReadonlyArray<ThreadMessage>): Thread => ({
	id: record.widgetId,
	anchor: record.anchor,
	messages,
	resolved: Boolean(record.resolved),
	createdAt: record.createdAt,
})

const toDoc = (record: DocRecord, corrections: ReadonlyArray<Correction>): Doc => ({
	id: record.widgetId,
	anchor: record.anchor,
	author: nullableId(record.author),
	content: record.content,
	corrections,
	createdAt: record.createdAt,
})

/** Groups child records under their parent's PocketBase record id. */
const groupBy = <T>(records: ReadonlyArray<T>, parentOf: (record: T) => string): Map<string, T[]> => {
	const grouped = new Map<string, T[]>()

	for (const record of records) {
		const parent = parentOf(record)
		const existing = grouped.get(parent)
		if (existing) existing.push(record)
		else grouped.set(parent, [record])
	}

	return grouped
}

const createPocketBaseSyncAdapter = ({
	baseUrl,
	onRemoteChange,
	client = new PocketBase(baseUrl),
}: PocketBaseSyncConfig): PocketBaseSync => {
	const threadIds: IdIndex = new Map()
	const docIds: IdIndex = new Map()
	const messageIds: IdIndex = new Map()
	const correctionIds: IdIndex = new Map()
	let watchedPage: string | null = null
	let publishTimer: ReturnType<typeof setTimeout> | undefined

	/** PocketBase filters are string-built, so values go through its escaping. */
	const pageFilter = (page: string) => client.filter('page = {:page}', { page })

	/**
	 * Children carry no page of their own, so they are filtered through the
	 * parent relation. That keeps the read to one round trip per collection
	 * instead of fetching parents first to build an id list.
	 */
	const childFilter = (relation: string, page: string) => client.filter(`${relation}.page = {:page}`, { page })

	const fetchSnapshot = async (page: string): Promise<SyncSnapshot> => {
		const [threadRecords, docRecords, messageRecords, correctionRecords] = await Promise.all([
			client.collection(THREADS).getFullList<ThreadRecord>({ filter: pageFilter(page), sort: 'createdAt' }),
			client.collection(DOCS).getFullList<DocRecord>({ filter: pageFilter(page), sort: 'createdAt' }),
			client.collection(MESSAGES).getFullList<MessageRecord>({
				filter: childFilter('thread', page),
				sort: 'timestamp',
			}),
			client.collection(CORRECTIONS).getFullList<CorrectionRecord>({
				filter: childFilter('doc', page),
				sort: 'timestamp',
			}),
		])

		threadIds.clear()
		docIds.clear()
		messageIds.clear()
		correctionIds.clear()
		for (const record of threadRecords) threadIds.set(record.widgetId, record.id)
		for (const record of docRecords) docIds.set(record.widgetId, record.id)
		for (const record of messageRecords) messageIds.set(record.widgetId, record.id)
		for (const record of correctionRecords) correctionIds.set(record.widgetId, record.id)

		const messagesByThread = groupBy(messageRecords, record => record.thread)
		const correctionsByDoc = groupBy(correctionRecords, record => record.doc)

		return {
			// A thread with no messages is deleted as far as the domain is
			// concerned, so it is dropped rather than rendered as an empty pin.
			threads: threadRecords
				.map(record => toThread(record, (messagesByThread.get(record.id) ?? []).map(toMessage)))
				.filter(thread => thread.messages.length > 0),
			docs: docRecords.map(record => toDoc(record, (correctionsByDoc.get(record.id) ?? []).map(toCorrection))),
		}
	}

	const publish = async (): Promise<void> => {
		if (!onRemoteChange || !watchedPage) return
		onRemoteChange(await fetchSnapshot(watchedPage))
	}

	/** Coalesces a burst of realtime events into a single refetch. */
	const schedulePublish = (): void => {
		clearTimeout(publishTimer)
		publishTimer = setTimeout(() => void publish(), PUBLISH_DEBOUNCE_MS)
	}

	/**
	 * Realtime delivers one record at a time; refetching the page keeps ordering
	 * and the id indexes consistent without reimplementing merge rules here.
	 */
	const onRecordChange = (_event: RecordSubscription<RecordModel>): void => {
		schedulePublish()
	}

	const updateIn = async (
		collection: string,
		index: IdIndex,
		id: string,
		data: Record<string, unknown>,
	): Promise<void> => {
		const recordId = index.get(id)
		if (!recordId) return
		await client.collection(collection).update(recordId, data)
	}

	const deleteFrom = async (collection: string, index: IdIndex, id: string): Promise<void> => {
		const recordId = index.get(id)
		if (!recordId) return
		await client.collection(collection).delete(recordId)
		index.delete(id)
	}

	return {
		load: fetchSnapshot,

		watch: async (page: string): Promise<void> => {
			watchedPage = page

			// Filtering server-side, so events for other pages never arrive.
			await client.collection(THREADS).subscribe('*', onRecordChange, { filter: pageFilter(page) })
			await client.collection(DOCS).subscribe('*', onRecordChange, { filter: pageFilter(page) })
			await client.collection(MESSAGES).subscribe('*', onRecordChange, { filter: childFilter('thread', page) })
			await client.collection(CORRECTIONS).subscribe('*', onRecordChange, { filter: childFilter('doc', page) })
		},

		unwatch: async (): Promise<void> => {
			watchedPage = null
			clearTimeout(publishTimer)
			await client.collection(THREADS).unsubscribe('*')
			await client.collection(DOCS).unsubscribe('*')
			await client.collection(MESSAGES).unsubscribe('*')
			await client.collection(CORRECTIONS).unsubscribe('*')
		},

		createThread: async (thread: Thread): Promise<void> => {
			const record = await client.collection(THREADS).create<ThreadRecord>({
				widgetId: thread.id,
				page: thread.anchor.page,
				host: hostOf(thread.anchor.page),
				anchor: thread.anchor,
				resolved: thread.resolved,
				createdAt: thread.createdAt,
				updatedAt: thread.createdAt,
			})
			threadIds.set(thread.id, record.id)

			// A thread is nothing without its opening message, and the domain
			// treats a messageless thread as deleted.
			const first = thread.messages[0]
			if (!first) return

			const message = await client.collection(MESSAGES).create<MessageRecord>({
				thread: record.id,
				widgetId: first.id,
				content: first.content,
				timestamp: first.timestamp,
				updatedAt: first.timestamp,
			})
			messageIds.set(first.id, message.id)
		},

		deleteThread: (threadId: ThreadId) => deleteFrom(THREADS, threadIds, threadId),

		setThreadResolved: (threadId, resolved) =>
			updateIn(THREADS, threadIds, threadId, { resolved, updatedAt: Date.now() }),

		moveThread: (threadId, anchor: PinAnchor) =>
			updateIn(THREADS, threadIds, threadId, {
				anchor,
				page: anchor.page,
				host: hostOf(anchor.page),
				updatedAt: Date.now(),
			}),

		/**
		 * A row insert, not a read-modify-write of a JSON array. That is the
		 * point of normalizing: two concurrent replies can no longer overwrite
		 * one another.
		 */
		createMessage: async (threadId: ThreadId, message: ThreadMessage): Promise<void> => {
			const parent = threadIds.get(threadId)
			if (!parent) return

			const record = await client.collection(MESSAGES).create<MessageRecord>({
				thread: parent,
				widgetId: message.id,
				content: message.content,
				timestamp: message.timestamp,
				updatedAt: message.timestamp,
			})
			messageIds.set(message.id, record.id)
		},

		deleteMessage: (_threadId: ThreadId, messageId: MessageId) => deleteFrom(MESSAGES, messageIds, messageId),

		createDoc: async (doc: Doc): Promise<void> => {
			const record = await client.collection(DOCS).create<DocRecord>({
				widgetId: doc.id,
				page: doc.anchor.page,
				host: hostOf(doc.anchor.page),
				anchor: doc.anchor,
				content: doc.content,
				createdAt: doc.createdAt,
				updatedAt: doc.createdAt,
			})
			docIds.set(doc.id, record.id)
		},

		deleteDoc: (docId: DocId) => deleteFrom(DOCS, docIds, docId),

		moveDoc: (docId, anchor: PinAnchor) =>
			updateIn(DOCS, docIds, docId, {
				anchor,
				page: anchor.page,
				host: hostOf(anchor.page),
				updatedAt: Date.now(),
			}),

		createCorrection: async (docId: DocId, correction: Correction): Promise<void> => {
			const parent = docIds.get(docId)
			if (!parent) return

			const record = await client.collection(CORRECTIONS).create<CorrectionRecord>({
				doc: parent,
				widgetId: correction.id,
				content: correction.content,
				status: correction.status,
				timestamp: correction.timestamp,
				updatedAt: correction.timestamp,
			})
			correctionIds.set(correction.id, record.id)
		},

		setCorrectionStatus: (_docId: DocId, correctionId: CorrectionId, status: CorrectionStatus) =>
			updateIn(CORRECTIONS, correctionIds, correctionId, { status, updatedAt: Date.now() }),

		deleteCorrection: (_docId: DocId, correctionId: CorrectionId) =>
			deleteFrom(CORRECTIONS, correctionIds, correctionId),
	}
}

export { createPocketBaseSyncAdapter }
export type { PocketBaseSync, PocketBaseSyncConfig }
