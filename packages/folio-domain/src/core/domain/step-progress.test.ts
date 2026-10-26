import { describe, expect, it } from 'vitest'
import { anIssue } from '@thom/folio-domain/test/records'
import { progressLabel, stepProgress } from './step-progress'

const step = (id: string, status: 'open' | 'in_progress' | 'blocked' | 'done' | 'cancelled') =>
	anIssue(id, { kind: 'ticket', status })

describe('stepProgress', () => {
	it('counts done against everything that is not cancelled', () => {
		const got = stepProgress([step('a', 'done'), step('b', 'open'), step('c', 'in_progress'), step('d', 'blocked')])

		expect(got).toEqual({ done: 1, total: 4 })
	})

	it('leaves cancelled steps out of both sides, as the server does', () => {
		expect(stepProgress([step('a', 'done'), step('b', 'cancelled')])).toEqual({ done: 1, total: 1 })
	})

	it('is empty for no steps', () => {
		expect(stepProgress([])).toEqual({ done: 0, total: 0 })
	})
})

describe('progressLabel', () => {
	it('reads as a count', () => {
		expect(progressLabel({ done: 2, total: 4 })).toBe('2 of 4 done')
	})

	it('says nothing when there is nothing to count', () => {
		expect(progressLabel({ done: 0, total: 0 })).toBeUndefined()
	})
})
