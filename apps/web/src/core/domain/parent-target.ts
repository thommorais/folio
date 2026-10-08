import type { Issue } from './issue'
import type { Plan } from './plan'

type ParentTarget =
	| { readonly type: 'issue'; readonly id: string }
	| { readonly type: 'plan'; readonly id: string }
	| { readonly type: 'list'; readonly list: 'tickets' | 'plans' }

const parentOfIssue = (issue: Issue): ParentTarget => {
	if (issue.parentId !== undefined) return { type: 'issue', id: issue.parentId }
	if (issue.planId !== undefined) return { type: 'plan', id: issue.planId }

	return { type: 'list', list: 'tickets' }
}

const parentOfPlan = (plan: Plan): ParentTarget =>
	plan.ticketId !== undefined ? { type: 'issue', id: plan.ticketId } : { type: 'list', list: 'plans' }

export { parentOfIssue, parentOfPlan }
export type { ParentTarget }
