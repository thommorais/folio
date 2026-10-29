import { describe, expect, it } from 'vitest'
import { createPinAnchor } from '../value-objects/pin-anchor.vo'
import { createInitialState, type WidgetState } from '../value-objects/widget-state.vo'
import { moveDraftAnchor } from './move-draft.service'

const anchorA = createPinAnchor('/html/body/p[1]', { x: 0.1, y: 0.2 }, '/home')
const anchorB = createPinAnchor('/html/body/p[2]', { x: 0.7, y: 0.8 }, '/home')

const composing = (): WidgetState => ({
	...createInitialState(),
	mode: 'composing-thread',
	pendingAnchor: anchorA,
})

describe('moveDraftAnchor', () => {
	it('replaces the pending anchor while composing a thread', () => {
		expect(moveDraftAnchor(composing(), anchorB).pendingAnchor).toEqual(anchorB)
	})

	it('replaces the pending anchor while composing a doc', () => {
		const state = { ...composing(), mode: 'composing-doc' as const }
		expect(moveDraftAnchor(state, anchorB).pendingAnchor).toEqual(anchorB)
	})

	it('keeps the composing mode so the open composer is not dismissed', () => {
		expect(moveDraftAnchor(composing(), anchorB).mode).toBe('composing-thread')
	})

	it('is a no-op when there is no pending anchor', () => {
		const state = createInitialState()
		expect(moveDraftAnchor(state, anchorB)).toEqual(state)
	})

	it('is a no-op when merely arming, before a point has been chosen', () => {
		const state = { ...createInitialState(), mode: 'arming-thread' as const }
		expect(moveDraftAnchor(state, anchorB)).toEqual(state)
	})
})
