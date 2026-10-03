import { describe, expect, it } from 'vitest'
import { aPlan, anIssue } from '_/test/records'
import type { IssueId } from './issue'
import type { PlanId } from './plan'
import { parentOfIssue, parentOfPlan } from './parent-target'

describe('parentOfIssue', () => {
	it('is the parent issue when there is one', () => {
		const got = parentOfIssue(anIssue('a', { parentId: 'p' as IssueId }))

		expect(got).toEqual({ type: 'issue', id: 'p' })
	})

	it('prefers the parent issue over the plan', () => {
		const got = parentOfIssue(anIssue('a', { kind: 'todo', parentId: 'p' as IssueId, planId: 'pl' as PlanId }))

		expect(got).toEqual({ type: 'issue', id: 'p' })
	})

	it('is the plan for a todo with no parent issue', () => {
		const got = parentOfIssue(anIssue('a', { kind: 'todo', planId: 'pl' as PlanId }))

		expect(got).toEqual({ type: 'plan', id: 'pl' })
	})

	it('is the tickets list for a top-level ticket', () => {
		expect(parentOfIssue(anIssue('a'))).toEqual({ type: 'list', list: 'tickets' })
	})

	it('is the todos list for a loose todo', () => {
		expect(parentOfIssue(anIssue('a', { kind: 'todo' }))).toEqual({ type: 'list', list: 'todos' })
	})
})

describe('parentOfPlan', () => {
	it('is the ticket the plan sits under', () => {
		expect(parentOfPlan(aPlan('pl', { ticketId: 't' as IssueId }))).toEqual({ type: 'issue', id: 't' })
	})

	it('is the plans list for a loose plan', () => {
		expect(parentOfPlan(aPlan('pl'))).toEqual({ type: 'list', list: 'plans' })
	})
})
