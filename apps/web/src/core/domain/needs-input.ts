import { ISSUE_STATUS, isTerminal, type Issue } from './issue'

const DECISION_WAYFINDERS = ['research', 'prototype', 'grilling'] as const

type InputReason = 'pending' | (typeof DECISION_WAYFINDERS)[number] | 'decision'

const inputReasons = (issue: Issue): readonly InputReason[] => {
	if (isTerminal(issue.status)) return []

	const wayfinder = DECISION_WAYFINDERS.find(type => type === issue.wayfinder)

	return [
		...(issue.status === ISSUE_STATUS.PENDING ? (['pending'] as const) : []),
		...(wayfinder === undefined ? [] : [wayfinder]),
		...(issue.tags.includes('decision') ? (['decision'] as const) : []),
	]
}

const needsInput = (issues: readonly Issue[]): readonly Issue[] =>
	issues.filter(issue => inputReasons(issue).length > 0)

export { inputReasons, needsInput }
export type { InputReason }
