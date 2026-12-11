import type { Safe } from '@thom/safe-return'
import type { Decision, DecisionStatus } from '../domain/decision'

const DecisionsError = {
	NotFound: 'not-found',
	Conflict: 'conflict',
	Unavailable: 'unavailable',
} as const

type DecisionsError = (typeof DecisionsError)[keyof typeof DecisionsError]

type DecisionListOptions = {
	readonly status?: DecisionStatus
}

type DecisionAction = 'accept' | 'reject' | 'deprecate'

type DecisionOptionDraft = {
	readonly key: string
	readonly text: string
	readonly pros?: readonly string[]
	readonly cons?: readonly string[]
}

type DecisionDraft = {
	readonly title: string
	readonly context: string
	readonly drivers?: readonly string[]
	readonly options?: readonly DecisionOptionDraft[]
	readonly chosen: string
	readonly outcome: string
	readonly why: string
	readonly positive?: readonly string[]
	readonly negative?: readonly string[]
	readonly links?: readonly string[]
}

type DecisionsPort = {
	readonly list: (project: string, options: DecisionListOptions) => Promise<Safe<readonly Decision[], DecisionsError>>
	readonly get: (project: string, number: number) => Promise<Safe<Decision, DecisionsError>>
	readonly setStatus: (
		project: string,
		number: number,
		action: DecisionAction,
	) => Promise<Safe<Decision, DecisionsError>>
	readonly versions: (project: string, number: number) => Promise<Safe<readonly Decision[], DecisionsError>>
	readonly revise: (project: string, number: number, draft: DecisionDraft) => Promise<Safe<Decision, DecisionsError>>
}

export { DecisionsError }
export type { DecisionAction, DecisionDraft, DecisionListOptions, DecisionsPort }
