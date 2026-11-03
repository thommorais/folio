import PocketBase, { type RecordModel, type RecordSubscription } from 'pocketbase'
import type { SyncPort, SyncSnapshot } from '../../application/ports/sync.port'
import type { Correction, CorrectionId, CorrectionStatus } from '../../domain/entities/correction.entity'
import type { Doc, DocId } from '../../domain/entities/doc.entity'
import type { MessageId, ThreadMessage } from '../../domain/entities/message.entity'
import type { Thread, ThreadId } from '../../domain/entities/thread.entity'
import type { AuthorId } from '../../domain/value-objects/author.vo'
import type { PinAnchor } from '../../domain/value-objects/pin-anchor.vo'

const API = '/api/folio/feedback'

const THREADS = 'journ_feedback_threads'
const DOCS = 'journ_feedback_docs'
const MESSAGES = 'journ_feedback_messages'
const CORRECTIONS = 'journ_feedback_corrections'

const PUBLISH_DEBOUNCE_MS = 100

type Location = { readonly host: string; readonly page: string }

const locate = (page: string): Location => {
	const slash = page.indexOf('/')
	if (slash === -1) return { host: page.toLowerCase(), page: '/' }
	return { host: page.slice(0, slash).toLowerCase(), page: page.slice(slash) }
}

type WireAnchor = Omit<PinAnchor, 'page'> & { readonly page: string }

const toWire = (anchor: PinAnchor): WireAnchor => ({ ...anchor, page: locate(anchor.page).page })

const fromWire = (host: string, anchor: WireAnchor): PinAnchor => ({ ...anchor, page: `${host}${anchor.page}` })

const nullableId = (value: string | undefined): AuthorId | null => (value ? value : null)

type ItemView = {
	id: string
	author: string
	content: string
	timestamp: number
}

type CorrectionView = ItemView & { status: CorrectionStatus }

type ThreadView = {
	id: string
	host: string
	anchor: WireAnchor
	messages: ItemView[]
	resolved: boolean
	createdAt: number
}

type DocView = {
	id: string
	host: string
	anchor: WireAnchor
	author: string
	content: string
	corrections: CorrectionView[]
	createdAt: number
}

type PageView = { threads?: ThreadView[]; docs?: DocView[] }

type FolioSyncConfig = {
	readonly baseUrl?: string
	readonly onRemoteChange?: (snapshot: SyncSnapshot) => void
	readonly client?: PocketBase
}

type FolioSync = SyncPort & {
	watch: (page: string) => Promise<void>
	unwatch: () => Promise<void>
}

const toMessage = (view: ItemView): ThreadMessage => ({
	id: view.id,
	author: nullableId(view.author),
	content: view.content,
	timestamp: view.timestamp,
})

const toCorrection = (view: CorrectionView): Correction => ({
	id: view.id,
	author: nullableId(view.author),
	content: view.content,
	status: view.status,
	timestamp: view.timestamp,
})

const toThread = (view: ThreadView, host: string): Thread => ({
	id: view.id,
	anchor: fromWire(host, view.anchor),
	messages: view.messages.map(toMessage),
	resolved: Boolean(view.resolved),
	createdAt: view.createdAt,
})

const toDoc = (view: DocView, host: string): Doc => ({
	id: view.id,
	anchor: fromWire(host, view.anchor),
	author: nullableId(view.author),
	content: view.content,
	corrections: view.corrections.map(toCorrection),
	createdAt: view.createdAt,
})

const item = ({ id, content, timestamp }: ThreadMessage | Correction) => ({ id, content, timestamp })

const path = (...segments: string[]): string => [API, ...segments.map(encodeURIComponent)].join('/')

const createFolioSyncAdapter = ({
	baseUrl,
	onRemoteChange,
	client = new PocketBase(baseUrl),
}: FolioSyncConfig): FolioSync => {
	let watchedPage: string | null = null
	let publishTimer: ReturnType<typeof setTimeout> | undefined

	const send = (target: string, method: string, body?: unknown): Promise<unknown> =>
		client.send(target, body === undefined ? { method } : { method, body })

	const fetchSnapshot = async (page: string): Promise<SyncSnapshot> => {
		if (!client.authStore.isValid) return { threads: [], docs: [] }

		const location = locate(page)
		const response = (await client.send(API, { method: 'GET', query: location })) as PageView

		return {
			threads: (response.threads ?? [])
				.map(view => toThread(view, location.host))
				.filter(thread => thread.messages.length > 0),
			docs: (response.docs ?? []).map(view => toDoc(view, location.host)),
		}
	}

	const publish = async (): Promise<void> => {
		if (!onRemoteChange || !watchedPage) return
		onRemoteChange(await fetchSnapshot(watchedPage))
	}

	const onRecordChange = (_event: RecordSubscription<RecordModel>): void => {
		clearTimeout(publishTimer)
		publishTimer = setTimeout(() => void publish(), PUBLISH_DEBOUNCE_MS)
	}

	const pageFilter = (prefix: string, page: string) =>
		client.filter(`${prefix}host = {:host} && ${prefix}page = {:page}`, locate(page))

	return {
		load: fetchSnapshot,

		watch: async (page: string): Promise<void> => {
			watchedPage = page

			await client.collection(THREADS).subscribe('*', onRecordChange, { filter: pageFilter('', page) })
			await client.collection(DOCS).subscribe('*', onRecordChange, { filter: pageFilter('', page) })
			await client.collection(MESSAGES).subscribe('*', onRecordChange, { filter: pageFilter('thread.', page) })
			await client.collection(CORRECTIONS).subscribe('*', onRecordChange, { filter: pageFilter('doc.', page) })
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
			await send(path('threads'), 'POST', {
				id: thread.id,
				host: locate(thread.anchor.page).host,
				anchor: toWire(thread.anchor),
				createdAt: thread.createdAt,
				messages: thread.messages.map(item),
			})
		},

		deleteThread: async (threadId: ThreadId): Promise<void> => {
			await send(path('threads', threadId), 'DELETE')
		},

		setThreadResolved: async (threadId: ThreadId, resolved: boolean): Promise<void> => {
			await send(path('threads', threadId), 'PATCH', { resolved })
		},

		moveThread: async (threadId: ThreadId, anchor: PinAnchor): Promise<void> => {
			await send(path('threads', threadId), 'PATCH', { anchor: toWire(anchor) })
		},

		createMessage: async (threadId: ThreadId, message: ThreadMessage): Promise<void> => {
			await send(path('threads', threadId, 'messages'), 'POST', item(message))
		},

		deleteMessage: async (threadId: ThreadId, messageId: MessageId): Promise<void> => {
			await send(path('threads', threadId, 'messages', messageId), 'DELETE')
		},

		createDoc: async (doc: Doc): Promise<void> => {
			await send(path('docs'), 'POST', {
				id: doc.id,
				host: locate(doc.anchor.page).host,
				anchor: toWire(doc.anchor),
				content: doc.content,
				createdAt: doc.createdAt,
			})
		},

		deleteDoc: async (docId: DocId): Promise<void> => {
			await send(path('docs', docId), 'DELETE')
		},

		moveDoc: async (docId: DocId, anchor: PinAnchor): Promise<void> => {
			await send(path('docs', docId), 'PATCH', { anchor: toWire(anchor) })
		},

		createCorrection: async (docId: DocId, correction: Correction): Promise<void> => {
			await send(path('docs', docId, 'corrections'), 'POST', item(correction))
		},

		setCorrectionStatus: async (docId: DocId, correctionId: CorrectionId, status: CorrectionStatus): Promise<void> => {
			await send(path('docs', docId, 'corrections', correctionId), 'PATCH', { status })
		},

		deleteCorrection: async (docId: DocId, correctionId: CorrectionId): Promise<void> => {
			await send(path('docs', docId, 'corrections', correctionId), 'DELETE')
		},
	}
}

export { createFolioSyncAdapter }
export type { FolioSync, FolioSyncConfig }
