import type { Safe } from '@thom/safe-return'
import type { Plan } from '../domain/plan'

const PlansError = {
	NotFound: 'not-found',
	Unavailable: 'unavailable',
} as const

type PlansError = (typeof PlansError)[keyof typeof PlansError]

type PlansPort = {
	readonly list: (project: string) => Promise<Safe<readonly Plan[], PlansError>>
	readonly get: (project: string, plan: string) => Promise<Safe<Plan, PlansError>>
}

export { PlansError }
export type { PlansPort }
