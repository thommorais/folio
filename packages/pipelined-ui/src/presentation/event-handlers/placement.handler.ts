import type { WidgetStateManager } from '../../application/use-cases/widget-state.manager'

export type PlacementHandler = {
	attach: () => void
	detach: () => void
	syncCursor: (isArmed: boolean) => void
}

type PlacementHandlerConfig = {
	stateManager: WidgetStateManager
	host: Element
}

const ARMED_CURSOR = 'crosshair'

const isWidgetEvent = (event: Event, host: Element): boolean => event.composedPath().includes(host)

export const createPlacementHandler = ({ stateManager, host }: PlacementHandlerConfig): PlacementHandler => {
	const isArmed = (): boolean => {
		const { mode } = stateManager.getState()
		return mode === 'arming-thread' || mode === 'arming-doc'
	}

	const onClick = (event: MouseEvent): void => {
		if (!isArmed()) return
		if (isWidgetEvent(event, host)) return

		const target = event.target
		if (!(target instanceof Element)) return

		event.preventDefault()
		event.stopPropagation()

		stateManager.placeAt(target, event.clientX, event.clientY)
	}

	const onKeyDown = (event: KeyboardEvent): void => {
		if (event.key === 'Escape' && stateManager.getState().mode !== 'idle') stateManager.cancelPlacement()
	}

	const syncCursor = (armed: boolean): void => {
		document.documentElement.style.cursor = armed ? ARMED_CURSOR : ''
	}

	return {
		attach: (): void => {
			document.addEventListener('click', onClick, true)
			document.addEventListener('keydown', onKeyDown)
		},

		detach: (): void => {
			document.removeEventListener('click', onClick, true)
			document.removeEventListener('keydown', onKeyDown)
			syncCursor(false)
		},

		syncCursor,
	}
}
