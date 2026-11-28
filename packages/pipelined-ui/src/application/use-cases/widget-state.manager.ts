import type { CorrectionId } from '../../domain/entities/correction.entity'
import type { Doc, DocId } from '../../domain/entities/doc.entity'
import type { Thread, ThreadId } from '../../domain/entities/thread.entity'
import { moveMenuSelection, runCommand } from '../../domain/services/command.service'
import { createDocService } from '../../domain/services/doc.service'
import { WIDGET_COMMANDS } from '../../domain/services/menu.service'
import { moveDocAnchor, moveThreadAnchor } from '../../domain/services/move-anchor.service'
import { moveDraftAnchor } from '../../domain/services/move-draft.service'
import { createThreadService } from '../../domain/services/thread.service'
import type { AuthorId } from '../../domain/value-objects/author.vo'
import {
	beginDrag,
	cancelDrag,
	draggedPin,
	endDrag,
	exceedsThreshold,
	markMoved,
	trackDrag,
} from '../../domain/value-objects/drag-state.vo'
import type { CommandId } from '../../domain/value-objects/menu-state.vo'
import { closeMenu, openMenu, selectedCommand, setQuery } from '../../domain/value-objects/menu-state.vo'
import { createPinAnchor } from '../../domain/value-objects/pin-anchor.vo'
import { setPosition as setPositionOn, type WidgetPosition } from '../../domain/value-objects/preferences.vo'
import type { PanelTab, PinKind, WidgetState } from '../../domain/value-objects/widget-state.vo'
import { createStateWithData } from '../../domain/value-objects/widget-state.vo'
import type { AnchorPort } from '../ports/anchor.port'
import type { ClockPort } from '../ports/clock.port'
import type { DirectoryEntry } from '../ports/directory.port'
import type { IdPort } from '../ports/id.port'
import type { PagePort } from '../ports/page.port'
import type { StoragePort } from '../ports/storage.port'
import type { SyncPort, SyncSnapshot } from '../ports/sync.port'
import { createSyncDispatcher } from './sync-dispatcher'

export type StateChangeListener = (state: WidgetState) => void

export type WidgetStateManager = {
	getState: () => WidgetState
	initialize: (storageKey: string, defaultPosition?: WidgetPosition) => void
	setPosition: (position: WidgetPosition) => void
	toggleOpen: () => void
	armPlacement: (kind: PinKind) => void
	cancelPlacement: () => void
	placeAt: (element: Element, clientX: number, clientY: number) => void
	setPanelTab: (tab: PanelTab) => void
	openMenu: () => void
	closeMenu: () => void
	toggleMenu: () => void
	setMenuQuery: (query: string) => void
	moveMenuSelection: (delta: number) => void
	runCommand: (commandId: CommandId) => void
	activateSelectedCommand: () => void
	beginPinDrag: (kind: PinKind | 'draft', id: string, clientX: number, clientY: number) => void
	updatePinDrag: (clientX: number, clientY: number) => boolean
	dropPin: (element: Element, clientX: number, clientY: number) => void
	cancelPinDrag: () => void
	startThread: (author: AuthorId | null, content: string) => void
	replyToThread: (threadId: ThreadId, author: AuthorId | null, content: string) => void
	deleteMessage: (threadId: ThreadId, messageId: string) => void
	deleteThread: (threadId: ThreadId) => void
	toggleResolved: (threadId: ThreadId) => void
	openThread: (threadId: ThreadId | null) => void
	toggleShowResolved: () => void
	getVisibleThreads: () => ReadonlyArray<Thread>
	getThreadsForPage: () => ReadonlyArray<Thread>
	getActiveThread: () => Thread | null
	startDoc: (author: AuthorId | null, content: string) => void
	submitCorrection: (docId: DocId, author: AuthorId | null, content: string) => void
	acceptCorrection: (docId: DocId, correctionId: CorrectionId) => void
	dismissCorrection: (docId: DocId, correctionId: CorrectionId) => void
	deleteCorrection: (docId: DocId, correctionId: CorrectionId) => void
	deleteDoc: (docId: DocId) => void
	openDoc: (docId: DocId | null) => void
	getVisibleDocs: () => ReadonlyArray<Doc>
	getDocsForPage: () => ReadonlyArray<Doc>
	getActiveDoc: () => Doc | null
	applySnapshot: (snapshot: SyncSnapshot) => void
	applyDirectory: (entries: ReadonlyArray<DirectoryEntry>) => void
	reload: () => Promise<void>
	subscribe: (listener: StateChangeListener) => () => void
}

type WidgetStateManagerConfig = {
	storage: StoragePort
	anchors: AnchorPort
	ids: IdPort
	clock: ClockPort
	page: PagePort
	/** A provider so hosts can supply the port after construction. */
	sync?: SyncPort | null | (() => SyncPort | null)
}

export const createWidgetStateManager = ({
	storage,
	anchors,
	ids,
	clock,
	page,
	sync = null,
}: WidgetStateManagerConfig): WidgetStateManager => {
	const remote = createSyncDispatcher(typeof sync === 'function' ? sync : () => sync)
	const threadService = createThreadService()
	const docService = createDocService()
	let state: WidgetState = createStateWithData([], [])
	let storageKey = 'pipelined-feedback'
	const listeners = new Set<StateChangeListener>()

	const notifyListeners = (): void => {
		for (const listener of listeners) {
			listener(state)
		}
	}

	const commit = (newState: WidgetState): void => {
		state = newState

		// With a sync port the remote is the source of truth; localStorage is
		// only the fallback store when the widget runs standalone.
		if (!remote.enabled) {
			storage.save(storageKey, {
				threads: newState.threads,
				docs: newState.docs,
				preferences: newState.preferences,
			})
		}

		notifyListeners()
	}

	/** Applies a local transition, then pushes the matching remote write. */
	const commitAndPush = (
		newState: WidgetState,
		operation: string,
		call: (port: SyncPort) => Promise<void> | undefined,
	): void => {
		commit(newState)
		void remote.dispatch(operation, call)
	}

	const findThread = (source: WidgetState, threadId: ThreadId): Thread | undefined =>
		source.threads.find(thread => thread.id === threadId)

	const findDoc = (source: WidgetState, docId: DocId): Doc | undefined => source.docs.find(doc => doc.id === docId)

	const transition = (newState: WidgetState): void => {
		state = newState
		notifyListeners()
	}

	const draftMessage = (author: AuthorId | null, content: string) => ({
		id: ids.next(),
		author,
		content,
		timestamp: clock.now(),
	})

	return {
		getState: () => state,

		/**
		 * Replaces the synced data with a fresh snapshot, leaving transient UI
		 * state (open panel, active thread, in-flight drag) alone so a realtime
		 * update from another client cannot disturb what this one is doing.
		 */
		applySnapshot: (snapshot: SyncSnapshot): void => {
			transition({
				...state,
				threads: snapshot.threads,
				docs: snapshot.docs,
				preferences: snapshot.preferences ?? state.preferences,
			})
		},

		/**
		 * Refetches the current page from the sync port. Needed because the first
		 * load runs during initialize(), which happens before the user signs in:
		 * an unauthenticated read returns nothing, so the team's data would stay
		 * invisible until something else refreshed it.
		 */
		/**
		 * Replaces the author-id -> name map. Rebuilt rather than merged: a name
		 * that has gone from the directory should stop being shown.
		 */
		applyDirectory: (entries: ReadonlyArray<DirectoryEntry>): void => {
			transition({ ...state, directory: new Map(entries.map(entry => [entry.id, entry.name])) })
		},

		reload: async (): Promise<void> => {
			const snapshot = await remote.load(page.current())
			if (!snapshot) return

			transition({
				...state,
				threads: snapshot.threads,
				docs: snapshot.docs,
				preferences: snapshot.preferences ?? state.preferences,
			})
		},

		initialize: (key: string, defaultPosition?: WidgetPosition): void => {
			storageKey = key
			const data = storage.load(storageKey)

			// The host attribute seeds the corner; a stored choice overrides it.
			const preferences = data.hasStoredPosition
				? data.preferences
				: { ...data.preferences, position: defaultPosition ?? data.preferences.position }

			state = createStateWithData(data.threads, data.docs, preferences)

			if (remote.enabled) {
				// Render immediately from whatever is local, then replace it with
				// the remote snapshot once it arrives.
				notifyListeners()

				void remote.load(page.current()).then(snapshot => {
					if (!snapshot) return

					// Merged into the state as it stands, not rebuilt from the
					// snapshot: the user may have opened the panel while this was in
					// flight, and rebuilding would snap it shut.
					transition({
						...state,
						threads: snapshot.threads,
						docs: snapshot.docs,
						preferences: snapshot.preferences ?? preferences,
					})
				})

				return
			}

			storage.save(storageKey, { threads: data.threads, docs: data.docs, preferences })
			notifyListeners()
		},

		setPosition: (position: WidgetPosition): void => {
			const next = setPositionOn(state, position)

			commitAndPush(next, 'savePreferences', port => port.savePreferences?.(next.preferences))
		},

		toggleOpen: (): void => {
			transition(threadService.toggleOpen(state))
		},

		armPlacement: (kind: PinKind): void => {
			transition(threadService.armPlacement(state, kind))
		},

		cancelPlacement: (): void => {
			transition(threadService.cancelPlacement(state))
		},

		placeAt: (element: Element, clientX: number, clientY: number): void => {
			const target = anchors.describe(element, clientX, clientY)
			const anchor = createPinAnchor(target.xpath, target.offsetRatio, page.current())
			const kind: PinKind = state.mode === 'arming-doc' ? 'doc' : 'thread'

			transition(threadService.beginComposing(state, anchor, kind))
		},

		setPanelTab: (tab: PanelTab): void => {
			transition(threadService.setPanelTab(state, tab))
		},

		openMenu: (): void => {
			transition(openMenu(state))
		},

		closeMenu: (): void => {
			transition(closeMenu(state))
		},

		toggleMenu: (): void => {
			transition(state.menu.isOpen ? closeMenu(state) : openMenu(state))
		},

		setMenuQuery: (query: string): void => {
			transition(setQuery(state, query))
		},

		moveMenuSelection: (delta: number): void => {
			transition(moveMenuSelection(state, delta))
		},

		runCommand: (commandId: CommandId): void => {
			transition(runCommand(state, commandId))
		},

		activateSelectedCommand: (): void => {
			const command = selectedCommand(WIDGET_COMMANDS, state)
			if (command) transition(runCommand(state, command.id))
		},

		beginPinDrag: (kind: PinKind | 'draft', id: string, clientX: number, clientY: number): void => {
			transition(beginDrag(state, { kind, id, originX: clientX, originY: clientY }))
		},

		updatePinDrag: (clientX: number, clientY: number): boolean => {
			if (!state.drag) return false

			const promoted = state.drag.moved || exceedsThreshold(state, clientX, clientY)
			if (!promoted) return false

			transition(trackDrag(state.drag.moved ? state : markMoved(state), clientX, clientY))
			return true
		},

		dropPin: (element: Element, clientX: number, clientY: number): void => {
			const pin = draggedPin(state)
			if (!pin) {
				transition(endDrag(state))
				return
			}

			const target = anchors.describe(element, clientX, clientY)
			const anchor = createPinAnchor(target.xpath, target.offsetRatio, page.current())

			// A draft has no entity yet, so its position lives on pendingAnchor
			// and must not be persisted until the comment is actually posted.
			if (pin.kind === 'draft') {
				transition(endDrag(moveDraftAnchor(state, anchor)))
				return
			}

			const moved = pin.kind === 'doc' ? moveDocAnchor(state, pin.id, anchor) : moveThreadAnchor(state, pin.id, anchor)

			commitAndPush(endDrag(moved), pin.kind === 'doc' ? 'moveDoc' : 'moveThread', port =>
				pin.kind === 'doc' ? port.moveDoc?.(pin.id, anchor) : port.moveThread?.(pin.id, anchor),
			)
		},

		cancelPinDrag: (): void => {
			if (state.drag) transition(cancelDrag(state))
		},

		startThread: (author: AuthorId | null, content: string): void => {
			const anchor = state.pendingAnchor
			if (!anchor) return

			const id = ids.next()
			const next = threadService.startThread(state, { id, anchor, message: draftMessage(author, content) })
			const created = findThread(next, id)

			commitAndPush(next, 'createThread', port => (created ? port.createThread?.(created) : undefined))
		},

		replyToThread: (threadId: ThreadId, author: AuthorId | null, content: string): void => {
			const next = threadService.replyToThread(state, threadId, draftMessage(author, content))
			const messages = findThread(next, threadId)?.messages
			const added = messages?.[messages.length - 1]

			commitAndPush(next, 'createMessage', port => (added ? port.createMessage?.(threadId, added) : undefined))
		},

		deleteMessage: (threadId: ThreadId, messageId: string): void => {
			const next = threadService.deleteMessage(state, threadId, messageId)

			// Removing the last message removes the thread itself.
			const survives = findThread(next, threadId) !== undefined

			commitAndPush(next, survives ? 'deleteMessage' : 'deleteThread', port =>
				survives ? port.deleteMessage?.(threadId, messageId) : port.deleteThread?.(threadId),
			)
		},

		deleteThread: (threadId: ThreadId): void => {
			commitAndPush(threadService.deleteThread(state, threadId), 'deleteThread', port => port.deleteThread?.(threadId))
		},

		toggleResolved: (threadId: ThreadId): void => {
			const next = threadService.toggleResolved(state, threadId)
			const resolved = findThread(next, threadId)?.resolved

			commitAndPush(next, 'setThreadResolved', port =>
				resolved === undefined ? undefined : port.setThreadResolved?.(threadId, resolved),
			)
		},

		openThread: (threadId: ThreadId | null): void => {
			transition(threadService.openThread(state, threadId))
		},

		toggleShowResolved: (): void => {
			transition(threadService.toggleShowResolved(state))
		},

		getVisibleThreads: () => threadService.getVisibleThreads(state, page.current()),

		getThreadsForPage: () => threadService.getThreadsForPage(state, page.current()),

		getActiveThread: () => threadService.findThread(state, state.activeThreadId),

		startDoc: (author: AuthorId | null, content: string): void => {
			const anchor = state.pendingAnchor
			if (!anchor) return

			const id = ids.next()
			const next = docService.startDoc(state, { id, anchor, author, content, createdAt: clock.now() })
			const created = findDoc(next, id)

			commitAndPush(next, 'createDoc', port => (created ? port.createDoc?.(created) : undefined))
		},

		submitCorrection: (docId: DocId, author: AuthorId | null, content: string): void => {
			const next = docService.submitCorrection(state, docId, draftMessage(author, content))
			const corrections = findDoc(next, docId)?.corrections
			const added = corrections?.[corrections.length - 1]

			commitAndPush(next, 'createCorrection', port => (added ? port.createCorrection?.(docId, added) : undefined))
		},

		acceptCorrection: (docId: DocId, correctionId: CorrectionId): void => {
			const next = docService.acceptCorrection(state, docId, correctionId)
			const status = findDoc(next, docId)?.corrections.find(item => item.id === correctionId)?.status

			commitAndPush(next, 'setCorrectionStatus', port =>
				status ? port.setCorrectionStatus?.(docId, correctionId, status) : undefined,
			)
		},

		dismissCorrection: (docId: DocId, correctionId: CorrectionId): void => {
			const next = docService.dismissCorrection(state, docId, correctionId)
			const status = findDoc(next, docId)?.corrections.find(item => item.id === correctionId)?.status

			commitAndPush(next, 'setCorrectionStatus', port =>
				status ? port.setCorrectionStatus?.(docId, correctionId, status) : undefined,
			)
		},

		deleteCorrection: (docId: DocId, correctionId: CorrectionId): void => {
			commitAndPush(docService.deleteCorrection(state, docId, correctionId), 'deleteCorrection', port =>
				port.deleteCorrection?.(docId, correctionId),
			)
		},

		deleteDoc: (docId: DocId): void => {
			commitAndPush(docService.deleteDoc(state, docId), 'deleteDoc', port => port.deleteDoc?.(docId))
		},

		openDoc: (docId: DocId | null): void => {
			transition(docService.openDoc(state, docId))
		},

		getVisibleDocs: () => docService.getVisibleDocs(state, page.current()),

		getDocsForPage: () => docService.getDocsForPage(state, page.current()),

		getActiveDoc: () => docService.findDoc(state, state.activeDocId),

		subscribe: (listener: StateChangeListener): (() => void) => {
			listeners.add(listener)
			return () => listeners.delete(listener)
		},
	}
}
