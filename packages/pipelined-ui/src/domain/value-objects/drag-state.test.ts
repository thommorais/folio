import { describe, expect, it } from 'vitest'
import {
	beginDrag,
	cancelDrag,
	DRAG_THRESHOLD_PX,
	draggedPin,
	dragPosition,
	endDrag,
	exceedsThreshold,
	isDragging,
	markMoved,
	trackDrag,
} from './drag-state.vo'
import { createInitialState } from './widget-state.vo'

const started = () => beginDrag(createInitialState(), { kind: 'thread', id: 't1', originX: 100, originY: 200 })

describe('beginDrag', () => {
	it('records the pin being dragged and its origin', () => {
		const state = started()
		expect(state.drag).toEqual({
			kind: 'thread',
			id: 't1',
			originX: 100,
			originY: 200,
			moved: false,
			currentX: 100,
			currentY: 200,
		})
	})

	it('is not yet considered a drag until movement passes the threshold', () => {
		expect(isDragging(started())).toBe(false)
	})

	it('closes any open menu so the palette does not sit over the drag', () => {
		expect(started().menu.isOpen).toBe(false)
	})
})

describe('exceedsThreshold', () => {
	it('is false for movement under the threshold', () => {
		expect(exceedsThreshold(started(), 102, 201)).toBe(false)
	})

	it('is true once movement passes the threshold on either axis', () => {
		expect(exceedsThreshold(started(), 100 + DRAG_THRESHOLD_PX + 1, 200)).toBe(true)
		expect(exceedsThreshold(started(), 100, 200 - DRAG_THRESHOLD_PX - 1)).toBe(true)
	})

	it('measures diagonal distance, not per-axis', () => {
		expect(exceedsThreshold(started(), 110, 210)).toBe(true)
	})

	it('is false when no drag is in progress', () => {
		expect(exceedsThreshold(createInitialState(), 999, 999)).toBe(false)
	})
})

describe('markMoved', () => {
	it('promotes the gesture to a real drag', () => {
		const state = markMoved(started())
		expect(state.drag?.moved).toBe(true)
		expect(isDragging(state)).toBe(true)
	})

	it('is a no-op when nothing is being dragged', () => {
		const state = createInitialState()
		expect(markMoved(state)).toEqual(state)
	})
})

describe('trackDrag and dragPosition', () => {
	it('follows the pointer once the gesture is a real drag', () => {
		const state = trackDrag(markMoved(started()), 300, 400)
		expect(dragPosition(state)).toEqual({ x: 300, y: 400 })
	})

	it('reports no position before the threshold is passed', () => {
		expect(dragPosition(trackDrag(started(), 101, 201))).toBeNull()
	})

	it('is a no-op when nothing is being dragged', () => {
		const state = createInitialState()
		expect(trackDrag(state, 5, 5)).toEqual(state)
	})
})

describe('draggedPin', () => {
	it('reports the pin under the gesture only once it has moved', () => {
		expect(draggedPin(started())).toBeNull()
		expect(draggedPin(markMoved(started()))).toEqual({ kind: 'thread', id: 't1' })
	})
})

describe('endDrag and cancelDrag', () => {
	it('clears the gesture on end', () => {
		expect(endDrag(markMoved(started())).drag).toBeNull()
	})

	it('clears the gesture on cancel', () => {
		expect(cancelDrag(markMoved(started())).drag).toBeNull()
	})

	it('tolerates ending when no drag is active', () => {
		expect(endDrag(createInitialState()).drag).toBeNull()
	})
})
