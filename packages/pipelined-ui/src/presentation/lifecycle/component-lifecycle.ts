import type { WidgetStateManager } from '../../application/use-cases/widget-state.manager'
import type { WidgetPosition } from '../../domain/value-objects/preferences.vo'
import type { WidgetState } from '../../domain/value-objects/widget-state.vo'
import { isPlacing } from '../../domain/value-objects/widget-state.vo'
import { createPlacementHandler } from '../event-handlers/placement.handler'
import { createViewportObserver } from './viewport-observer'

export type ComponentLifecycle = {
	initialize: (
		storageKey: string,
		onStateChange: (state: WidgetState) => void,
		defaultPosition?: WidgetPosition,
	) => void
	cleanup: () => void
}

type ComponentLifecycleConfig = {
	stateManager: WidgetStateManager
	host: Element
	onViewportChange: () => void
}

export const createComponentLifecycle = ({
	stateManager,
	host,
	onViewportChange,
}: ComponentLifecycleConfig): ComponentLifecycle => {
	const placement = createPlacementHandler({ stateManager, host })
	const viewport = createViewportObserver({ onChange: onViewportChange, host })
	let unsubscribe: (() => void) | undefined

	return {
		initialize: (
			storageKey: string,
			onStateChange: (state: WidgetState) => void,
			defaultPosition?: WidgetPosition,
		): void => {
			unsubscribe = stateManager.subscribe(state => {
				placement.syncCursor(isPlacing(state))
				onStateChange(state)
			})
			stateManager.initialize(storageKey, defaultPosition)
			placement.attach()
			viewport.attach()
		},

		cleanup: (): void => {
			unsubscribe?.()
			unsubscribe = undefined
			placement.detach()
			viewport.detach()
		},
	}
}
