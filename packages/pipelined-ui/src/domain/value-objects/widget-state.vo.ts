import type { Doc, DocId } from '../entities/doc.entity'
import type { Thread, ThreadId } from '../entities/thread.entity'
import type { Directory } from './author.vo'
import type { DragState } from './drag-state.vo'
import { createInitialMenuState, type MenuState } from './menu-state.vo'
import type { PinAnchor } from './pin-anchor.vo'
import { createInitialPreferences, type Preferences } from './preferences.vo'

export type PinKind = 'thread' | 'doc'

export type PanelTab = PinKind | 'preferences'

/**
 * The panel has two top-level views. Inbox owns the thread/doc tabs; preferences
 * is a leaf. Both live in the one `activePanelTab` value, so the view and the
 * inbox tab are derived rather than stored separately and kept in sync.
 */
export type PanelView = 'inbox' | 'preferences'

export const panelViewOf = (tab: PanelTab): PanelView => (tab === 'preferences' ? 'preferences' : 'inbox')

export const inboxTabOf = (tab: PanelTab): PinKind => (tab === 'doc' ? 'doc' : 'thread')

export type PlacementMode = 'idle' | 'arming-thread' | 'arming-doc' | 'composing-thread' | 'composing-doc'

export type WidgetState = {
	readonly isOpen: boolean
	readonly threads: ReadonlyArray<Thread>
	readonly docs: ReadonlyArray<Doc>
	readonly mode: PlacementMode
	readonly pendingAnchor: PinAnchor | null
	readonly activeThreadId: ThreadId | null
	readonly activeDocId: DocId | null
	readonly showResolved: boolean
	readonly activePanelTab: PanelTab
	readonly menu: MenuState
	readonly lastTool: PinKind
	readonly drag: DragState | null
	readonly preferences: Preferences
	/** Author id -> display name, filled from the team directory. */
	readonly directory: Directory
	/** False until the first load settles, so "empty" can be told from "loading". */
	readonly hydrated: boolean
}

export const createInitialState = (): WidgetState => ({
	isOpen: false,
	threads: [],
	docs: [],
	mode: 'idle',
	pendingAnchor: null,
	activeThreadId: null,
	activeDocId: null,
	showResolved: false,
	activePanelTab: 'thread',
	menu: createInitialMenuState(),
	lastTool: 'thread',
	drag: null,
	preferences: createInitialPreferences(),
	directory: new Map(),
	hydrated: false,
})

export const createStateWithData = (
	threads: ReadonlyArray<Thread>,
	docs: ReadonlyArray<Doc>,
	preferences?: Preferences,
): WidgetState => ({
	...createInitialState(),
	threads,
	docs,
	preferences: preferences ?? createInitialPreferences(),
})

export const isPlacing = (state: WidgetState): boolean => state.mode === 'arming-thread' || state.mode === 'arming-doc'

export const isComposing = (state: WidgetState): boolean =>
	(state.mode === 'composing-thread' || state.mode === 'composing-doc') && state.pendingAnchor !== null

export const placingKind = (state: WidgetState): PinKind | null => {
	if (state.mode === 'arming-thread' || state.mode === 'composing-thread') return 'thread'
	if (state.mode === 'arming-doc' || state.mode === 'composing-doc') return 'doc'
	return null
}
