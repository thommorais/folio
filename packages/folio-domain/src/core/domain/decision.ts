import type { UserId } from './project'

const DECISION_STATUS = {
	PROPOSED: 'proposed',
	ACCEPTED: 'accepted',
	REJECTED: 'rejected',
	DEPRECATED: 'deprecated',
	SUPERSEDED: 'superseded',
} as const

const DECISION_STATUSES = [
	DECISION_STATUS.PROPOSED,
	DECISION_STATUS.ACCEPTED,
	DECISION_STATUS.REJECTED,
	DECISION_STATUS.DEPRECATED,
	DECISION_STATUS.SUPERSEDED,
] as const

type DecisionStatus = (typeof DECISION_STATUSES)[number]

type DecisionOption = {
	readonly key: string
	readonly text: string
	readonly pros: readonly string[]
	readonly cons: readonly string[]
}

type DecisionContent = {
	readonly title: string
	readonly context: string
	readonly drivers: readonly string[]
	readonly options: readonly DecisionOption[]
	readonly chosen: string | undefined
	readonly outcome: string
	readonly why: string
	readonly positive: readonly string[]
	readonly negative: readonly string[]
	readonly links: readonly string[]
}

type Decision = {
	readonly id: string
	readonly number: number
	readonly ref: string
	readonly slug: string
	readonly status: DecisionStatus
	readonly version: number
	readonly content: DecisionContent
	readonly issueId: string | undefined
	readonly interviewId: string | undefined
	readonly questionId: string | undefined
	readonly supersedes: string | undefined
	readonly supersededBy: string | undefined
	readonly decidedAt: Date | undefined
	readonly createdBy: UserId | undefined
	readonly createdAt: Date
	readonly updatedAt: Date
}

type DecisionVersion = {
	readonly version: number
	readonly status: DecisionStatus
	readonly content: DecisionContent
	readonly author: UserId | undefined
	readonly at: Date
}

type DecisionAction =
	| typeof DECISION_STATUS.ACCEPTED
	| typeof DECISION_STATUS.REJECTED
	| typeof DECISION_STATUS.DEPRECATED

const NEXT_STATUSES: Partial<Record<DecisionStatus, readonly DecisionAction[]>> = {
	[DECISION_STATUS.PROPOSED]: [DECISION_STATUS.ACCEPTED, DECISION_STATUS.REJECTED],
	[DECISION_STATUS.ACCEPTED]: [DECISION_STATUS.DEPRECATED],
}

type DecisionForm = {
	readonly title: string
	readonly context: string
	readonly drivers: string
	readonly chosen: string
	readonly outcome: string
	readonly why: string
	readonly positive: string
	readonly negative: string
	readonly links: string
}

const linesOf = (text: string): readonly string[] =>
	text
		.split('\n')
		.map(line => line.trim())
		.filter(line => line !== '')

const decisionForm = (content: DecisionContent): DecisionForm => ({
	title: content.title,
	context: content.context,
	drivers: content.drivers.join('\n'),
	chosen: content.chosen ?? '',
	outcome: content.outcome,
	why: content.why,
	positive: content.positive.join('\n'),
	negative: content.negative.join('\n'),
	links: content.links.join('\n'),
})

const applyDecisionForm = (content: DecisionContent, form: DecisionForm): DecisionContent => {
	const chosen = content.options.find(option => option.key === form.chosen)
	return {
		...content,
		title: form.title.trim(),
		context: form.context.trim(),
		drivers: linesOf(form.drivers),
		chosen: chosen?.key,
		outcome: chosen ? chosen.text : form.outcome.trim(),
		why: form.why.trim(),
		positive: linesOf(form.positive),
		negative: linesOf(form.negative),
		links: linesOf(form.links),
	}
}

const canReviseDecision = (decision: Decision): boolean => decision.status === DECISION_STATUS.PROPOSED

type DecisionSummary = {
	readonly proposed: number
	readonly accepted: number
	readonly retired: number
	readonly rejected: number
}

const isInForce = (status: DecisionStatus): boolean =>
	status === DECISION_STATUS.PROPOSED || status === DECISION_STATUS.ACCEPTED

const decisionSummary = (decisions: readonly Decision[]): DecisionSummary => {
	const count = (...statuses: readonly DecisionStatus[]) =>
		decisions.filter(decision => statuses.includes(decision.status)).length
	return {
		proposed: count(DECISION_STATUS.PROPOSED),
		accepted: count(DECISION_STATUS.ACCEPTED),
		retired: count(DECISION_STATUS.SUPERSEDED, DECISION_STATUS.DEPRECATED),
		rejected: count(DECISION_STATUS.REJECTED),
	}
}

type DecisionActivity = {
	readonly version: number
	readonly label: string
	readonly author: UserId | undefined
	readonly at: Date
}

const ACTIVITY_LABELS: Record<DecisionStatus, string> = {
	[DECISION_STATUS.PROPOSED]: 'Proposed',
	[DECISION_STATUS.ACCEPTED]: 'Accepted',
	[DECISION_STATUS.REJECTED]: 'Rejected',
	[DECISION_STATUS.DEPRECATED]: 'Deprecated',
	[DECISION_STATUS.SUPERSEDED]: 'Superseded',
}

const decisionActivity = (versions: readonly DecisionVersion[]): readonly DecisionActivity[] =>
	versions.map((version, index) => ({
		version: version.version,
		label: index > 0 && versions[index - 1]?.status === version.status ? 'Revised' : ACTIVITY_LABELS[version.status],
		author: version.author,
		at: version.at,
	}))

const decisionRef = (number: number): string => `ADR-${String(number).padStart(4, '0')}`

const decisionActions = (decision: Decision, user: UserId | undefined): readonly DecisionAction[] =>
	user !== undefined && decision.createdBy === user ? (NEXT_STATUSES[decision.status] ?? []) : []

export {
	applyDecisionForm,
	canReviseDecision,
	DECISION_STATUS,
	DECISION_STATUSES,
	decisionActions,
	decisionActivity,
	decisionForm,
	decisionRef,
	decisionSummary,
	isInForce,
}
export type {
	Decision,
	DecisionAction,
	DecisionActivity,
	DecisionContent,
	DecisionForm,
	DecisionOption,
	DecisionStatus,
	DecisionSummary,
	DecisionVersion,
}
