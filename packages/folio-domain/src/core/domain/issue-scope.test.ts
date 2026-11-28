import { describe, expect, it } from 'vitest'
import { anIssue } from '@thom/folio-domain/test/records'
import { inScope } from './issue-scope'

describe('inScope', () => {
	it('accepts anything when the filter names no tags', () => {
		expect(inScope(anIssue('a'), {})).toBe(true)
	})

	it('requires every tag, ignoring case', () => {
		const issue = anIssue('a', { tags: ['Design', 'web'] })

		expect(inScope(issue, { tags: ['design', 'WEB'] })).toBe(true)
		expect(inScope(issue, { tags: ['design', 'mcp'] })).toBe(false)
	})
})
