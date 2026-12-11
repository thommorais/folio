import type { Safe } from '@thom/safe-return'
import type { Plan } from '../domain/plan'

const PlansError = {
	NotFound: 'not-found',
	Invalid: 'invalid',
	Unavailable: 'unavailable',
} as const

type PlansError = (typeof PlansError)[keyof typeof PlansError]

type PlanDraft = {
	readonly title: string
	readonly goal: string
	readonly status: 'draft' | 'active' | 'done' | 'abandoned'
	readonly ticket?: string
}

type PlansPort = {
	readonly list: (project: string) => Promise<Safe<readonly Plan[], PlansError>>
	readonly get: (project: string, plan: string) => Promise<Safe<Plan, PlansError>>
	readonly create: (project: string, draft: PlanDraft) => Promise<Safe<Plan, PlansError>>
	readonly update: (project: string, plan: string, draft: PlanDraft) => Promise<Safe<Plan, PlansError>>
}

export { PlansError }
export type { PlanDraft, PlansPort }
