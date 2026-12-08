const DECISION_STATUSES = ['proposed', 'accepted', 'rejected', 'deprecated', 'superseded'] as const

type DecisionStatus = (typeof DECISION_STATUSES)[number]

type DecisionOption = {
	readonly key: string
	readonly text: string
	readonly pros: readonly string[]
	readonly cons: readonly string[]
}

type Decision = {
	readonly id: string
	readonly projectId: string
	readonly number: number
	readonly reference: string
	readonly slug: string
	readonly title: string
	readonly context: string
	readonly drivers: readonly string[]
	readonly options: readonly DecisionOption[]
	readonly chosen: string
	readonly outcome: string
	readonly why: string
	readonly positive: readonly string[]
	readonly negative: readonly string[]
	readonly links: readonly string[]
	readonly status: DecisionStatus
	readonly version: number
	readonly ticketId?: string
	readonly interviewId?: string
	readonly questionId: string
	readonly supersedes?: string
	readonly supersededBy?: string
	readonly decidedAt?: Date
	readonly createdBy: string
	readonly createdAt: Date
	readonly updatedAt: Date
}

const decisionRef = (number: number): string => `ADR-${String(number).padStart(4, '0')}`

const isSettled = (decision: Decision): boolean => decision.status !== 'proposed'

const decisionGroups = (decisions: readonly Decision[]): ReadonlyMap<DecisionStatus, readonly Decision[]> => {
	const groups = new Map<DecisionStatus, Decision[]>()
	for (const decision of decisions) {
		groups.set(decision.status, [...(groups.get(decision.status) ?? []), decision])
	}
	return groups
}

export { DECISION_STATUSES, decisionGroups, decisionRef, isSettled }
export type { Decision, DecisionOption, DecisionStatus }
