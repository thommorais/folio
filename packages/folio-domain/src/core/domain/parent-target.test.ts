import { describe, expect, it } from 'vitest'
import { aPlan, anIssue } from '@thom/folio-domain/test/records'
import type { IssueId } from './issue'
import type { PlanId } from './plan'
import { parentOfIssue, parentOfPlan } from './parent-target'

describe('parentOfIssue', () => {
	it('is the parent issue when there is one', () => {
		const got = parentOfIssue(anIssue('a', { parentId: 'p' as IssueId }))

		expect(got).toEqual({ type: 'issue', id: 'p' })
	})

	it('prefers the parent issue over the plan', () => {
		const got = parentOfIssue(anIssue('a', { parentId: 'p' as IssueId, planId: 'pl' as PlanId }))

		expect(got).toEqual({ type: 'issue', id: 'p' })
	})

	it('is the plan for a ticket with no parent issue', () => {
		const got = parentOfIssue(anIssue('a', { planId: 'pl' as PlanId }))

		expect(got).toEqual({ type: 'plan', id: 'pl' })
	})

	it('is the tickets list for a top-level ticket', () => {
		expect(parentOfIssue(anIssue('a'))).toEqual({ type: 'list', list: 'tickets' })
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
