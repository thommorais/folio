import { tinykeys } from 'tinykeys'
import type { WidgetStateManager } from '../../application/use-cases/widget-state.manager'
import { WIDGET_COMMANDS } from '../../domain/services/menu.service'

export type MenuKeydownHandler = {
	detach: () => void
}

type MenuKeydownHandlerConfig = {
	stateManager: WidgetStateManager
	target: Window | HTMLElement
}

const isTypingTarget = (event: KeyboardEvent): boolean => {
	const target = event.composedPath()[0]
	if (!(target instanceof HTMLElement)) return false

	return target.isContentEditable || target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement
}

export const createMenuKeydownHandler = ({ stateManager, target }: MenuKeydownHandlerConfig): MenuKeydownHandler => {
	const shortcuts: Record<string, (event: KeyboardEvent) => void> = {
		'$mod+k': event => {
			event.preventDefault()
			stateManager.toggleMenu()
		},
		Escape: () => {
			const state = stateManager.getState()
			if (state.menu.isOpen) {
				stateManager.closeMenu()
				return
			}
			if (state.mode !== 'idle') stateManager.cancelPlacement()
		},
		ArrowDown: event => {
			if (!stateManager.getState().menu.isOpen) return
			event.preventDefault()
			stateManager.moveMenuSelection(1)
		},
		ArrowUp: event => {
			if (!stateManager.getState().menu.isOpen) return
			event.preventDefault()
			stateManager.moveMenuSelection(-1)
		},
		Enter: event => {
			if (!stateManager.getState().menu.isOpen) return
			event.preventDefault()
			stateManager.activateSelectedCommand()
		},
	}

	for (const command of WIDGET_COMMANDS) {
		shortcuts[command.shortcut.toLowerCase()] = event => {
			if (isTypingTarget(event)) return
			if (stateManager.getState().menu.isOpen) return
			event.preventDefault()
			stateManager.runCommand(command.id)
		}
	}

	return { detach: tinykeys(target, shortcuts) }
}
