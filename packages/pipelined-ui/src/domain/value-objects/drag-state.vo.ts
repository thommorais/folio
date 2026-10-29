import { closeMenu } from './menu-state.vo'
import type { PinKind, WidgetState } from './widget-state.vo'

export const DRAG_THRESHOLD_PX = 4

export const DRAFT_PIN_ID = 'draft'

export type DragOrigin = {
	readonly kind: PinKind | 'draft'
	readonly id: string
	readonly originX: number
	readonly originY: number
}

export type DragState = DragOrigin & {
	readonly moved: boolean
	readonly currentX: number
	readonly currentY: number
}

export type DraggedPin = {
	readonly kind: PinKind | 'draft'
	readonly id: string
}

export const beginDrag = (state: WidgetState, origin: DragOrigin): WidgetState =>
	closeMenu({
		...state,
		drag: { ...origin, moved: false, currentX: origin.originX, currentY: origin.originY },
	})

export const exceedsThreshold = (state: WidgetState, clientX: number, clientY: number): boolean => {
	const drag = state.drag
	if (!drag) return false

	const dx = clientX - drag.originX
	const dy = clientY - drag.originY

	return Math.hypot(dx, dy) > DRAG_THRESHOLD_PX
}

export const markMoved = (state: WidgetState): WidgetState =>
	state.drag ? { ...state, drag: { ...state.drag, moved: true } } : state

export const trackDrag = (state: WidgetState, clientX: number, clientY: number): WidgetState =>
	state.drag ? { ...state, drag: { ...state.drag, currentX: clientX, currentY: clientY } } : state

export const dragPosition = (state: WidgetState): { readonly x: number; readonly y: number } | null =>
	state.drag?.moved ? { x: state.drag.currentX, y: state.drag.currentY } : null

export const isDragging = (state: WidgetState): boolean => state.drag?.moved === true

export const draggedPin = (state: WidgetState): DraggedPin | null =>
	state.drag?.moved ? { kind: state.drag.kind, id: state.drag.id } : null

export const endDrag = (state: WidgetState): WidgetState => ({ ...state, drag: null })

export const cancelDrag = (state: WidgetState): WidgetState => ({ ...state, drag: null })
