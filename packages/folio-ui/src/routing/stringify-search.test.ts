import { describe, expect, it } from 'vitest'
import { stringifySearch } from './stringify-search'

describe('stringifySearch', () => {
	it('keeps commas readable in a list value', () => {
		expect(stringifySearch({ statuses: 'open,in_progress,done' })).toBe('?statuses=open,in_progress,done')
	})

	it('still encodes every other reserved character', () => {
		expect(stringifySearch({ q: 'a&b=c d' })).toBe('?q=a%26b%3Dc+d')
	})
})
