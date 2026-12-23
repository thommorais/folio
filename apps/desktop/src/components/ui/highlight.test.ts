import { createRoot, createSignal, flush } from 'solid-js'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createHighlight, HIGHLIGHT_MS } from './highlight'

type Keys = readonly string[] | undefined

let dispose: (() => void) | undefined

const start = (initial: Keys) => {
	const [keys, setKeys] = createSignal<Keys>(initial)
	const [scope, setScope] = createSignal('one')
	const highlighted = createRoot(end => {
		dispose = end
		return createHighlight(keys, scope)
	})
	flush()
	return {
		highlighted,
		change: (next: Keys, nextScope?: string) => {
			setKeys(next)
			if (nextScope !== undefined) setScope(nextScope)
			flush()
		},
	}
}

const wait = (ms: number) => {
	vi.advanceTimersByTime(ms)
	flush()
}

describe('createHighlight', () => {
	beforeEach(() => {
		vi.useFakeTimers()
	})
	afterEach(() => {
		dispose?.()
		vi.useRealTimers()
	})

	it('highlights nothing in the first data', () => {
		const { highlighted, change } = start(undefined)
		change(['a', 'b'])

		expect(highlighted('a')).toBe(false)
	})

	it('highlights a new key for a short time', () => {
		const { highlighted, change } = start(['a'])
		change(['a', 'b'])

		expect([highlighted('a'), highlighted('b')]).toEqual([false, true])
		wait(HIGHLIGHT_MS)
		expect(highlighted('b')).toBe(false)
	})

	it('keeps a highlight when the same data arrives again', () => {
		const { highlighted, change } = start(['a'])
		change(['a', 'b'])
		wait(HIGHLIGHT_MS / 2)
		change(['a', 'b'])

		expect(highlighted('b')).toBe(true)
		wait(HIGHLIGHT_MS / 2)
		expect(highlighted('b')).toBe(false)
	})

	it('highlights a key that comes back', () => {
		const { highlighted, change } = start(['open'])
		change(['done'])
		change(['open'])

		expect(highlighted('open')).toBe(true)
	})

	it('highlights nothing when the subject changes', () => {
		const { highlighted, change } = start(['a'])
		change(['b'], 'two')

		expect(highlighted('b')).toBe(false)
	})
})
