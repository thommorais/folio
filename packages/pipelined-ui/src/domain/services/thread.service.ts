import type { MessageDraft } from '../entities/message.entity'
import type { Thread, ThreadDraft, ThreadId } from '../entities/thread.entity'
import { appendMessage, createThread, isEmpty, isOnPage, removeMessage, setResolved } from '../entities/thread.entity'
import type { PinAnchor } from '../value-objects/pin-anchor.vo'
import type { PanelTab, PinKind, WidgetState } from '../value-objects/widget-state.vo'

export type ThreadService = {
	startThread: (state: WidgetState, draft: ThreadDraft) => WidgetState
	replyToThread: (state: WidgetState, threadId: ThreadId, draft: MessageDraft) => WidgetState
	deleteMessage: (state: WidgetState, threadId: ThreadId, messageId: string) => WidgetState
	deleteThread: (state: WidgetState, threadId: ThreadId) => WidgetState
	toggleResolved: (state: WidgetState, threadId: ThreadId) => WidgetState
	openThread: (state: WidgetState, threadId: ThreadId | null) => WidgetState
	toggleOpen: (state: WidgetState) => WidgetState
	toggleShowResolved: (state: WidgetState) => WidgetState
	armPlacement: (state: WidgetState, kind: PinKind) => WidgetState
	beginComposing: (state: WidgetState, anchor: PinAnchor, kind: PinKind) => WidgetState
	cancelPlacement: (state: WidgetState) => WidgetState
	setPanelTab: (state: WidgetState, tab: PanelTab) => WidgetState
	getThreadsForPage: (state: WidgetState, page: string) => ReadonlyArray<Thread>
	getVisibleThreads: (state: WidgetState, page: string) => ReadonlyArray<Thread>
	findThread: (state: WidgetState, threadId: ThreadId | null) => Thread | null
}

const mapThread = (
	state: WidgetState,
	threadId: ThreadId,
	transform: (thread: Thread) => Thread,
): ReadonlyArray<Thread> => state.threads.map(thread => (thread.id === threadId ? transform(thread) : thread))

export const createThreadService = (): ThreadService => ({
	startThread: (state, draft) => ({
		...state,
		threads: [...state.threads, createThread(draft)],
		mode: 'idle',
		pendingAnchor: null,
		activeThreadId: draft.id,
	}),

	replyToThread: (state, threadId, draft) => ({
		...state,
		threads: mapThread(state, threadId, thread => appendMessage(thread, draft)),
	}),

	deleteMessage: (state, threadId, messageId) => ({
		...state,
		threads: state.threads
			.map(thread => (thread.id === threadId ? removeMessage(thread, messageId) : thread))
			.filter(thread => !isEmpty(thread)),
		activeThreadId: state.activeThreadId === threadId ? null : state.activeThreadId,
	}),

	deleteThread: (state, threadId) => ({
		...state,
		threads: state.threads.filter(thread => thread.id !== threadId),
		activeThreadId: state.activeThreadId === threadId ? null : state.activeThreadId,
	}),

	toggleResolved: (state, threadId) => ({
		...state,
		threads: mapThread(state, threadId, thread => setResolved(thread, !thread.resolved)),
		activeThreadId: null,
	}),

	openThread: (state, threadId) => ({
		...state,
		activeThreadId: threadId,
		activeDocId: null,
		mode: 'idle',
		pendingAnchor: null,
	}),

	toggleOpen: state => ({
		...state,
		isOpen: !state.isOpen,
		mode: 'idle',
		pendingAnchor: null,
	}),

	toggleShowResolved: state => ({
		...state,
		showResolved: !state.showResolved,
	}),

	armPlacement: (state, kind) => ({
		...state,
		mode: kind === 'thread' ? 'arming-thread' : 'arming-doc',
		pendingAnchor: null,
		activeThreadId: null,
		activeDocId: null,
	}),

	beginComposing: (state, anchor, kind) => ({
		...state,
		mode: kind === 'thread' ? 'composing-thread' : 'composing-doc',
		pendingAnchor: anchor,
		activeThreadId: null,
		activeDocId: null,
	}),

	cancelPlacement: state => ({
		...state,
		mode: 'idle',
		pendingAnchor: null,
	}),

	setPanelTab: (state, tab) => ({
		...state,
		activePanelTab: tab,
	}),

	getThreadsForPage: (state, page) => state.threads.filter(thread => isOnPage(thread, page)),

	getVisibleThreads: (state, page) =>
		state.threads.filter(thread => isOnPage(thread, page) && (state.showResolved || !thread.resolved)),

	findThread: (state, threadId) => state.threads.find(thread => thread.id === threadId) ?? null,
})
