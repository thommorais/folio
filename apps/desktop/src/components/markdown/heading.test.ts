import { describe, expect, it } from 'vitest'
import { headingId } from './heading'

describe('headingId', () => {
	it('lowercases words and joins them with hyphens', () => {
		expect(headingId('The Domain Layer')).toBe('the-domain-layer')
	})

	it('drops punctuation and accents keep their letters', () => {
		expect(headingId('Ports, use cases!')).toBe('ports-use-cases')
		expect(headingId('Café résumé')).toBe('café-résumé')
	})

	it('is empty for a heading made only of punctuation', () => {
		expect(headingId('—')).toBe('')
	})
})
