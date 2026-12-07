import { describe, expect, it } from 'vitest'
import { initials } from './workspace'

describe('initials', () => {
	it('takes the first letter of the first two words', () => {
		expect(initials('demo user name')).toBe('DU')
	})

	it('is empty for a blank name', () => {
		expect(initials('  ')).toBe('')
	})
})
