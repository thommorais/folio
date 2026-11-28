import type { WidgetStateManager } from '../../application/use-cases/widget-state.manager'
import type { PinKind } from '../../domain/value-objects/widget-state.vo'

export type PinDragHandler = {
	attach: () => void
	detach: () => void
}

type PinDragHandlerConfig = {
	stateManager: WidgetStateManager
	host: HTMLElement
	shadow: ShadowRoot
}

const DRAG_CURSOR = 'grabbing'

type PinTarget = {
	readonly kind: PinKind | 'draft'
	readonly id: string
}

const pinTargetOf = (event: PointerEvent): PinTarget | null => {
	for (const node of event.composedPath()) {
		if (!(node instanceof Element)) continue

		const threadId = node.getAttribute?.('data-pin-id')
		if (threadId) return { kind: 'thread', id: threadId }

		const docId = node.getAttribute?.('data-doc-pin-id')
		if (docId) return { kind: 'doc', id: docId }

		const draftId = node.getAttribute?.('data-draft-pin-id')
		if (draftId) return { kind: 'draft', id: draftId }
	}

	return null
}

/**
 * Finds the page element under the drop point. The widget's own overlay and pins
 * sit above the page and opt into pointer events, so they have to be hidden for
 * the duration of the hit test or they answer it themselves.
 */
const elementUnder = (host: HTMLElement, shadow: ShadowRoot, clientX: number, clientY: number): Element | null => {
	const hidden = Array.from(
		shadow.querySelectorAll<HTMLElement>('[data-pin-id], [data-doc-pin-id], [data-draft-pin-id]'),
	)
	const restore = hidden.map(node => node.style.visibility)

	for (const node of hidden) {
		node.style.visibility = 'hidden'
	}

	const previous = host.style.pointerEvents
	host.style.pointerEvents = 'none'

	const found = document.elementFromPoint(clientX, clientY)

	host.style.pointerEvents = previous
	for (const [index, node] of hidden.entries()) {
		node.style.visibility = restore[index] ?? ''
	}

	if (!found || found === host || host.contains(found)) return null

	return found
}

export const createPinDragHandler = ({ stateManager, host, shadow }: PinDragHandlerConfig): PinDragHandler => {
	const syncCursor = (dragging: boolean): void => {
		document.documentElement.style.cursor = dragging ? DRAG_CURSOR : ''
	}

	const onPointerDown = (event: PointerEvent): void => {
		if (event.button !== 0) return

		const pin = pinTargetOf(event)
		if (!pin) return

		// Placed pins are only draggable when no placement is in flight; the
		// draft pin is draggable precisely while its composer is open.
		const { mode } = stateManager.getState()
		if (pin.kind === 'draft') {
			if (mode !== 'composing-thread' && mode !== 'composing-doc') return
		} else if (mode !== 'idle') {
			return
		}

		stateManager.beginPinDrag(pin.kind, pin.id, event.clientX + window.scrollX, event.clientY + window.scrollY)
	}

	const onPointerMove = (event: PointerEvent): void => {
		if (!stateManager.getState().drag) return

		// Pin positions are document-space; pointer coords are viewport-space.
		if (stateManager.updatePinDrag(event.clientX + window.scrollX, event.clientY + window.scrollY)) {
			event.preventDefault()
			syncCursor(true)
		}
	}

	const onPointerUp = (event: PointerEvent): void => {
		const { drag } = stateManager.getState()
		if (!drag) return

		syncCursor(false)

		if (!drag.moved) {
			stateManager.cancelPinDrag()
			return
		}

		// A moved pin must not also register as a click that opens the thread.
		event.preventDefault()
		event.stopPropagation()

		const target = elementUnder(host, shadow, event.clientX, event.clientY)
		if (!target) {
			stateManager.cancelPinDrag()
			return
		}

		suppressNextClick()
		stateManager.dropPin(target, event.clientX, event.clientY)
	}

	// pointerup is followed by a click; without this the drop would also be
	// read as a pin click and open the thread.
	const suppressNextClick = (): void => {
		const swallow = (clickEvent: Event): void => {
			clickEvent.preventDefault()
			clickEvent.stopPropagation()
		}

		document.addEventListener('click', swallow, { capture: true, once: true })
	}

	const onKeyDown = (event: KeyboardEvent): void => {
		if (event.key !== 'Escape') return
		if (!stateManager.getState().drag) return

		syncCursor(false)
		stateManager.cancelPinDrag()
	}

	return {
		attach: (): void => {
			shadow.addEventListener('pointerdown', onPointerDown as EventListener)
			document.addEventListener('pointermove', onPointerMove)
			document.addEventListener('pointerup', onPointerUp, true)
			document.addEventListener('keydown', onKeyDown)
		},

		detach: (): void => {
			shadow.removeEventListener('pointerdown', onPointerDown as EventListener)
			document.removeEventListener('pointermove', onPointerMove)
			document.removeEventListener('pointerup', onPointerUp, true)
			document.removeEventListener('keydown', onKeyDown)
			syncCursor(false)
		},
	}
}
