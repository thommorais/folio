import type { Correction, CorrectionId } from '../../domain/entities/correction.entity'
import type { Doc, DocId } from '../../domain/entities/doc.entity'
import type { ThreadMessage } from '../../domain/entities/message.entity'
import type { Thread, ThreadId } from '../../domain/entities/thread.entity'
import type { PinAnchor } from '../../domain/value-objects/pin-anchor.vo'
import type { Preferences } from '../../domain/value-objects/preferences.vo'

export type SyncSnapshot = {
	readonly threads: ReadonlyArray<Thread>
	readonly docs: ReadonlyArray<Doc>
	readonly preferences?: Preferences
}

/**
 * A remote backend for widget data. Every method is optional apart from `load`,
 * so a consumer can adopt sync incrementally: whatever is missing simply is not
 * pushed. Rejections are reported through `onError` and never surface as an
 * unhandled promise.
 */
export type SyncPort = {
	load: (page: string) => Promise<SyncSnapshot>

	createThread?: (thread: Thread) => Promise<void>
	deleteThread?: (threadId: ThreadId) => Promise<void>
	setThreadResolved?: (threadId: ThreadId, resolved: boolean) => Promise<void>
	moveThread?: (threadId: ThreadId, anchor: PinAnchor) => Promise<void>

	createMessage?: (threadId: ThreadId, message: ThreadMessage) => Promise<void>
	deleteMessage?: (threadId: ThreadId, messageId: string) => Promise<void>

	createDoc?: (doc: Doc) => Promise<void>
	deleteDoc?: (docId: DocId) => Promise<void>
	moveDoc?: (docId: DocId, anchor: PinAnchor) => Promise<void>

	createCorrection?: (docId: DocId, correction: Correction) => Promise<void>
	setCorrectionStatus?: (docId: DocId, correctionId: CorrectionId, status: Correction['status']) => Promise<void>
	deleteCorrection?: (docId: DocId, correctionId: CorrectionId) => Promise<void>

	savePreferences?: (preferences: Preferences) => Promise<void>

	/**
	 * Starts pushing changes for a page. Implemented by backends that support
	 * live updates; the widget calls it once a session exists, since a
	 * subscription is only authorized while the user is signed in.
	 */
	watch?: (page: string) => Promise<void>
	unwatch?: () => Promise<void>

	onError?: (error: unknown, operation: string) => void
}
