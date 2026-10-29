import type { PinAnchor } from '../value-objects/pin-anchor.vo'
import type { WidgetState } from '../value-objects/widget-state.vo'

export const moveDraftAnchor = (state: WidgetState, anchor: PinAnchor): WidgetState =>
	state.pendingAnchor ? { ...state, pendingAnchor: anchor } : state
