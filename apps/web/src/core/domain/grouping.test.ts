import { describe, expect, it } from 'vitest'
import { ISSUE_KIND, type Issue, type IssueId } from './issue'
import type { Plan, PlanId } from './plan'
import { groupPlans } from './grouping'

const ticket = (id: string): Issue => ({ id: id as IssueId, kind: ISSUE_KIND.TICKET, title: id }) as Issue

const plan = (id: string, over: Partial<Plan> = {}): Plan =>
	({ id: id as PlanId, title: id, ticketId: undefined, ...over }) as Plan

const keys = (groups: ReturnType<typeof groupPlans>) =>
	groups.map(group => [group.target?.kind ?? 'none', group.target?.id ?? '', group.items.map(item => item.id)])

describe('groupPlans', () => {
	it('groups plans by ticket and leaves ticketless plans last', () => {
		const groups = groupPlans(
			[plan('p0'), plan('p1', { ticketId: 'k1' as IssueId }), plan('p2', { ticketId: 'k1' as IssueId })],
			[ticket('k1')],
		)

		expect(keys(groups)).toEqual([
			['ticket', 'k1', ['p1', 'p2']],
			['none', '', ['p0']],
		])
	})

	it('treats an unresolved ticket as ungrouped', () => {
		const groups = groupPlans([plan('p1', { ticketId: 'gone' as IssueId })], [])

		expect(keys(groups)).toEqual([['none', '', ['p1']]])
	})
})
