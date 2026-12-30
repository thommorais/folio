import { describe, expect, it } from 'vitest'
import { fitMiddle } from './fit-middle'

const fit = (text: string, width: number) => fitMiddle(text, width, value => Array.from(value).length)

describe('fitMiddle', () => {
	it('keeps a text that fits', () => {
		expect(fit('abcdefghij', 10)).toBe('abcdefghij')
	})

	it('cuts the middle and keeps both ends', () => {
		expect(fit('abcdefghij', 7)).toBe('abc…hij')
		expect(fit('abcdefghij', 6)).toBe('abc…ij')
	})

	it('leaves no space beside the ellipsis', () => {
		expect(fit('alpha beta gamma', 12)).toBe('alpha…gamma')
	})

	it('shows the ellipsis alone when nothing else fits', () => {
		expect(fit('abcdefghij', 1)).toBe('…')
	})

	it('does not split a character made of two code units', () => {
		expect(fit('🙂🙂🙂🙂🙂🙂', 3)).toBe('🙂…🙂')
	})
})
