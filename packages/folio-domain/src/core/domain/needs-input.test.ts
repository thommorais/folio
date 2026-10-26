import { describe, expect, it } from 'vitest'
import { anIssue } from '@thom/folio-domain/test/records'
import { inputReasons, needsInput } from './needs-input'

describe('inputReasons', () => {
	it('names every reason a ticket waits on the user', () => {
		const issue = anIssue('a', { status: 'pending', wayfinder: 'grilling', tags: ['decision', 'web'] })

		expect(inputReasons(issue)).toEqual(['pending', 'grilling', 'decision'])
	})

	it('counts research and prototype decisions, not maps or tasks', () => {
		expect(inputReasons(anIssue('a', { wayfinder: 'research' }))).toEqual(['research'])
		expect(inputReasons(anIssue('b', { wayfinder: 'prototype' }))).toEqual(['prototype'])
		expect(inputReasons(anIssue('c', { wayfinder: 'map' }))).toEqual([])
		expect(inputReasons(anIssue('d', { wayfinder: 'task' }))).toEqual([])
	})

	it('has nothing to ask once the ticket is done or cancelled', () => {
		expect(inputReasons(anIssue('a', { status: 'done', tags: ['decision'] }))).toEqual([])
		expect(inputReasons(anIssue('b', { status: 'cancelled', wayfinder: 'grilling' }))).toEqual([])
	})
})

describe('needsInput', () => {
	it('keeps only tickets with a reason', () => {
		const issues = [anIssue('a', { tags: ['decision'] }), anIssue('b'), anIssue('c', { status: 'pending' })]

		expect(needsInput(issues).map(issue => issue.id)).toEqual(['a', 'c'])
	})
})
