import type { Safe } from '@thom/safe-return'
import type { Decision, DecisionStatus } from '../domain/decision'

const DecisionsError = {
	NotFound: 'not-found',
	Unavailable: 'unavailable',
} as const

type DecisionsError = (typeof DecisionsError)[keyof typeof DecisionsError]

type DecisionListOptions = {
	readonly status?: DecisionStatus
}

type DecisionsPort = {
	readonly list: (project: string, options: DecisionListOptions) => Promise<Safe<readonly Decision[], DecisionsError>>
	readonly get: (project: string, number: number) => Promise<Safe<Decision, DecisionsError>>
}

export { DecisionsError }
export type { DecisionListOptions, DecisionsPort }
