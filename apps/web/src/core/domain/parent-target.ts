import { ISSUE_KIND, type Issue } from './issue'
import type { Plan } from './plan'

export type ParentTarget =
	| { readonly type: 'issue'; readonly id: string }
	| { readonly type: 'plan'; readonly id: string }
	| { readonly type: 'list'; readonly list: 'tickets' | 'todos' | 'plans' }

export const parentOfIssue = (issue: Issue): ParentTarget => {
	if (issue.parentId !== undefined) return { type: 'issue', id: issue.parentId }
	if (issue.planId !== undefined) return { type: 'plan', id: issue.planId }

	return { type: 'list', list: issue.kind === ISSUE_KIND.TICKET ? 'tickets' : 'todos' }
}

export const parentOfPlan = (plan: Plan): ParentTarget =>
	plan.ticketId !== undefined ? { type: 'issue', id: plan.ticketId } : { type: 'list', list: 'plans' }
