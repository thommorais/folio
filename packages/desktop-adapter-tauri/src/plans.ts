import { PlansError, type PlanDraft, type PlansPort } from '@thom/desktop-core/ports/plans'
import { err, ok } from '@thom/safe-return'
import { type PlanDto, toPlan } from './dto'
import { type CallFailure, call, type Invoke } from './invoke'

const toPlansError = (failure: CallFailure): PlansError =>
	failure === 'not-found' ? PlansError.NotFound : failure === 'invalid' ? PlansError.Invalid : PlansError.Unavailable

const createTauriPlans = (invoke: Invoke): PlansPort => ({
	list: async project => {
		const result = await call<PlanDto[]>(invoke, 'list_plans', { project })
		return result.success ? ok(result.data.map(toPlan)) : err(toPlansError(result.error))
	},
	get: async (project, plan) => {
		const result = await call<PlanDto>(invoke, 'show_plan', { project, plan })
		return result.success ? ok(toPlan(result.data)) : err(toPlansError(result.error))
	},
	update: async (project, plan, draft: PlanDraft) => {
		const result = await call<PlanDto>(invoke, 'update_plan', { project, plan, draft })
		return result.success ? ok(toPlan(result.data)) : err(toPlansError(result.error))
	},
	create: async (project, draft) => {
		const result = await call<PlanDto>(invoke, 'create_plan', { project, draft })
		return result.success ? ok(toPlan(result.data)) : err(toPlansError(result.error))
	},
})

export { createTauriPlans }
