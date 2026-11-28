import { describe, expect, it, vi } from 'vitest'
import { memoLast } from './memo-last'

describe('memoLast', () => {
	it('returns the same value for the same key without building it again', () => {
		const make = vi.fn((key: string) => ({ key }))
		const read = memoLast(make)

		const first = read('a')
		const second = read('a')

		expect(second).toBe(first)
		expect(make).toHaveBeenCalledTimes(1)
	})

	it('builds a new value when the key changes', () => {
		const read = memoLast((key: string) => ({ key }))

		const first = read('a')

		expect(read('b')).not.toBe(first)
		expect(read('b').key).toBe('b')
	})

	it('builds again when the key goes back to an earlier one', () => {
		const make = vi.fn((key: string) => ({ key }))
		const read = memoLast(make)

		read('a')
		read('b')
		read('a')

		expect(make).toHaveBeenCalledTimes(3)
	})
})
