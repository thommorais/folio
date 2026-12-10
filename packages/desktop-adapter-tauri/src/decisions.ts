import { DecisionsError, type DecisionDraft, type DecisionsPort } from '@thom/desktop-core/ports/decisions'
import { err, ok } from '@thom/safe-return'
import { type DecisionDto, toDecision } from './dto'
import { type CallFailure, call, type Invoke } from './invoke'

const toDecisionsError = (failure: CallFailure): DecisionsError =>
	failure === 'not-found'
		? DecisionsError.NotFound
		: failure === 'conflict'
			? DecisionsError.Conflict
			: DecisionsError.Unavailable

const createTauriDecisions = (invoke: Invoke): DecisionsPort => ({
	list: async (project, { status }) => {
		const result = await call<DecisionDto[]>(invoke, 'list_decisions', { project, status: status ?? null })
		return result.success ? ok(result.data.map(toDecision)) : err(toDecisionsError(result.error))
	},
	get: async (project, number) => {
		const result = await call<DecisionDto>(invoke, 'show_decision', { project, number })
		return result.success ? ok(toDecision(result.data)) : err(toDecisionsError(result.error))
	},
	revise: async (project, number, draft: DecisionDraft) => {
		const result = await call<DecisionDto>(invoke, 'revise_decision', { project, number, draft })
		return result.success ? ok(toDecision(result.data)) : err(toDecisionsError(result.error))
	},
	versions: async (project, number) => {
		const result = await call<DecisionDto[]>(invoke, 'decision_versions', { project, number })
		return result.success ? ok(result.data.map(toDecision)) : err(toDecisionsError(result.error))
	},
	setStatus: async (project, number, action) => {
		const result = await call<DecisionDto>(invoke, 'set_decision_status', { project, number, action })
		return result.success ? ok(toDecision(result.data)) : err(toDecisionsError(result.error))
	},
})

export { createTauriDecisions }
