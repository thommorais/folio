import { describe, expect, it } from 'vitest'
import { anIssue } from '_/test/records'
import type { IssueId } from './issue'
import { inScope } from './issue-scope'

const parent = 'parent' as IssueId

describe('inScope', () => {
	it('accepts anything when the filter names no parent or tags', () => {
		expect(inScope(anIssue('a'), {})).toBe(true)
	})

	it('accepts a child of the named parent', () => {
		expect(inScope(anIssue('a', { parentId: parent }), { parentId: parent })).toBe(true)
	})

	it('refuses the parent itself, which shares the kind and project of its children', () => {
		expect(inScope(anIssue('parent'), { parentId: parent })).toBe(false)
	})

	it('refuses an issue under another parent', () => {
		expect(inScope(anIssue('a', { parentId: 'other' as IssueId }), { parentId: parent })).toBe(false)
	})

	it('refuses a top-level issue when a parent is named', () => {
		expect(inScope(anIssue('a'), { parentId: parent })).toBe(false)
	})

	it('requires every tag, ignoring case', () => {
		const issue = anIssue('a', { tags: ['Design', 'web'] })

		expect(inScope(issue, { tags: ['design', 'WEB'] })).toBe(true)
		expect(inScope(issue, { tags: ['design', 'mcp'] })).toBe(false)
	})
})
