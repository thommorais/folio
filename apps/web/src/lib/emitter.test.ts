import { describe, expect, it, vi } from 'vitest'
import { createEmitter } from './emitter'

describe('createEmitter', () => {
	it('tells every listener about a value', () => {
		const emitter = createEmitter<number>()
		const first = vi.fn()
		const second = vi.fn()
		emitter.on(first)
		emitter.on(second)

		emitter.emit(3)

		expect(first).toHaveBeenCalledWith(3)
		expect(second).toHaveBeenCalledWith(3)
	})

	it('stops telling a listener once it is removed', () => {
		const emitter = createEmitter<number>()
		const listener = vi.fn()

		emitter.on(listener)()
		emitter.emit(1)

		expect(listener).not.toHaveBeenCalled()
	})

	it('keeps the other listeners when one is removed', () => {
		const emitter = createEmitter<void>()
		const kept = vi.fn()
		emitter.on(kept)
		emitter.on(() => {})()

		emitter.emit()

		expect(kept).toHaveBeenCalledTimes(1)
	})

	it('treats the same function added twice as one listener', () => {
		const emitter = createEmitter<void>()
		const listener = vi.fn()
		emitter.on(listener)
		emitter.on(listener)

		emitter.emit()

		expect(listener).toHaveBeenCalledTimes(1)
	})
})
