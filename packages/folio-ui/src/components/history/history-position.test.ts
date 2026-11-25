import { describe, expect, it } from 'vitest'
import { canGoBack, canGoForward, nextPosition, startPosition } from './history-position'

describe('history position', () => {
	it('starts with nothing ahead', () => {
		const position = startPosition(3)

		expect(canGoBack(position)).toBe(true)
		expect(canGoForward(position)).toBe(false)
	})

	it('cannot go back from the first entry', () => {
		expect(canGoBack(startPosition(0))).toBe(false)
	})

	it('keeps the entries ahead after going back', () => {
		const position = nextPosition(startPosition(4), 'BACK', 3)

		expect(canGoForward(position)).toBe(true)
	})

	it('drops the entries ahead on a push', () => {
		const back = nextPosition(startPosition(4), 'BACK', 3)
		const position = nextPosition(back, 'PUSH', 4)

		expect(canGoForward(position)).toBe(false)
	})

	it('keeps the entries ahead on a replace', () => {
		const back = nextPosition(startPosition(4), 'GO', 1)
		const position = nextPosition(back, 'REPLACE', 1)

		expect(canGoForward(position)).toBe(true)
	})

	it('reaches the end after going forward to it', () => {
		const back = nextPosition(startPosition(4), 'GO', 2)
		const position = nextPosition(back, 'FORWARD', 4)

		expect(canGoForward(position)).toBe(false)
	})
})
