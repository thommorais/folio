import { describe, expect, it } from 'vitest'
import { countByParent } from './child-count'

describe('countByParent', () => {
	it('counts the rows under each parent', () => {
		expect(countByParent(['a', 'b', 'a', 'a'])).toEqual(new Map([['a', 3], ['b', 1]]))
	})

	it('ignores rows without a parent', () => {
		expect(countByParent(['', undefined, 'a'])).toEqual(new Map([['a', 1]]))
	})

	it('is empty when nothing has a parent', () => {
		expect(countByParent([])).toEqual(new Map())
	})
})
