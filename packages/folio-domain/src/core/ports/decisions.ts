import type { Result } from '@thom/folio-domain/lib/result'
import type { Decision, DecisionAction, DecisionContent, DecisionStatus, DecisionVersion } from '../domain/decision'

type DecisionListOptions = {
	readonly status?: DecisionStatus
}

type DecisionsPort = {
	readonly list: (project: string, options?: DecisionListOptions) => Promise<Result<readonly Decision[]>>
	readonly get: (project: string, number: number) => Promise<Result<Decision>>
	readonly versions: (project: string, number: number) => Promise<Result<readonly DecisionVersion[]>>
	readonly revise: (project: string, number: number, content: DecisionContent) => Promise<Result<Decision>>
	readonly setStatus: (project: string, number: number, status: DecisionAction) => Promise<Result<Decision>>
}

export type { DecisionListOptions, DecisionsPort }
