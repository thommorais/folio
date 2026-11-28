import { describe, expect, it } from 'vitest'
import { createPinAnchor } from '../value-objects/pin-anchor.vo'
import { createInitialState, type WidgetState } from '../value-objects/widget-state.vo'
import { moveDocAnchor, moveThreadAnchor } from './move-anchor.service'

const anchorA = createPinAnchor('/html/body/div[1]', { x: 0.2, y: 0.3 }, '/home')
const anchorB = createPinAnchor('/html/body/div[2]', { x: 0.8, y: 0.9 }, '/home')

const stateWith = (): WidgetState => ({
	...createInitialState(),
	threads: [
		{
			id: 't1',
			anchor: anchorA,
			resolved: false,
			createdAt: 1,
			messages: [{ id: 'm1', author: 'Thom', content: 'hi', timestamp: 1 }],
		},
		{
			id: 't2',
			anchor: anchorA,
			resolved: false,
			createdAt: 2,
			messages: [{ id: 'm2', author: 'Thom', content: 'yo', timestamp: 2 }],
		},
	],
	docs: [{ id: 'd1', anchor: anchorA, author: 'Thom', content: 'doc', createdAt: 1, corrections: [] }],
})

describe('moveThreadAnchor', () => {
	it('replaces the anchor of the targeted thread', () => {
		const state = moveThreadAnchor(stateWith(), 't1', anchorB)
		expect(state.threads[0]?.anchor).toEqual(anchorB)
	})

	it('leaves other threads untouched', () => {
		const state = moveThreadAnchor(stateWith(), 't1', anchorB)
		expect(state.threads[1]?.anchor).toEqual(anchorA)
	})

	it('preserves the thread messages and resolved flag', () => {
		const before = stateWith()
		const state = moveThreadAnchor(before, 't1', anchorB)
		expect(state.threads[0]?.messages).toEqual(before.threads[0]?.messages)
		expect(state.threads[0]?.resolved).toBe(false)
	})

	it('is a no-op for an unknown thread id', () => {
		const before = stateWith()
		expect(moveThreadAnchor(before, 'nope', anchorB).threads).toEqual(before.threads)
	})
})

describe('moveDocAnchor', () => {
	it('replaces the anchor of the targeted doc', () => {
		expect(moveDocAnchor(stateWith(), 'd1', anchorB).docs[0]?.anchor).toEqual(anchorB)
	})

	it('preserves the doc content and corrections', () => {
		const state = moveDocAnchor(stateWith(), 'd1', anchorB)
		expect(state.docs[0]?.content).toBe('doc')
		expect(state.docs[0]?.corrections).toEqual([])
	})

	it('is a no-op for an unknown doc id', () => {
		const before = stateWith()
		expect(moveDocAnchor(before, 'nope', anchorB).docs).toEqual(before.docs)
	})
})
