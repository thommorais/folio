import { describe, expect, it } from 'vitest'
import { anIssue } from '_/test/records'
import { progressLabel, todoProgress } from './todo-progress'

const todo = (id: string, status: 'open' | 'in_progress' | 'blocked' | 'done' | 'cancelled') =>
	anIssue(id, { kind: 'todo', status })

describe('todoProgress', () => {
	it('counts done against everything that is not cancelled', () => {
		const got = todoProgress([todo('a', 'done'), todo('b', 'open'), todo('c', 'in_progress'), todo('d', 'blocked')])

		expect(got).toEqual({ done: 1, total: 4 })
	})

	it('leaves cancelled todos out of both sides, as the server does', () => {
		expect(todoProgress([todo('a', 'done'), todo('b', 'cancelled')])).toEqual({ done: 1, total: 1 })
	})

	it('is empty for no todos', () => {
		expect(todoProgress([])).toEqual({ done: 0, total: 0 })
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
