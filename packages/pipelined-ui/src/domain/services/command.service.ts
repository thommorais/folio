import type { CommandId } from '../value-objects/menu-state.vo'
import { closeMenu, moveSelection, visibleCommands } from '../value-objects/menu-state.vo'
import type { PanelTab, PinKind, WidgetState } from '../value-objects/widget-state.vo'
import { WIDGET_COMMANDS } from './menu.service'

const armTool = (state: WidgetState, kind: PinKind): WidgetState => {
	const armed = kind === 'thread' ? 'arming-thread' : 'arming-doc'
	const alreadyArmed = state.mode === armed

	return closeMenu({
		...state,
		mode: alreadyArmed ? 'idle' : armed,
		pendingAnchor: null,
		activeThreadId: null,
		activeDocId: null,
		lastTool: kind,
	})
}

const openPanel = (state: WidgetState, tab: PanelTab): WidgetState =>
	closeMenu({
		...state,
		isOpen: true,
		activePanelTab: tab,
		mode: 'idle',
		pendingAnchor: null,
	})

export const runCommand = (state: WidgetState, commandId: CommandId): WidgetState => {
	switch (commandId) {
		case 'comment':
			return armTool(state, 'thread')
		case 'doc':
			return armTool(state, 'doc')
		case 'threads':
			return openPanel(state, 'thread')
		case 'docs-list':
			return openPanel(state, 'doc')
		case 'preferences':
			return openPanel(state, 'preferences')
		case 'show-resolved':
			return { ...state, showResolved: !state.showResolved }
		default:
			return state
	}
}

export const moveMenuSelection = (state: WidgetState, delta: number): WidgetState =>
	moveSelection(state, delta, visibleCommands(WIDGET_COMMANDS, state).length)
