import type { Sort, PlanSortField } from './sort'
import type { Result } from '_/lib/result'
import type { Plan, PlanStatus } from '../domain/plan'

export type PlanFilter = {
	readonly id?: string
	readonly sort?: Sort<PlanSortField>
	readonly ticketId?: string
	readonly status?: readonly PlanStatus[]
	readonly tags?: readonly string[]
	readonly search?: string
	readonly limit?: number
	readonly offset?: number
}

export type PlanQuery = {
	readonly project: string
	readonly filter: PlanFilter
}

export type PlansPort = {
	readonly count: (project: string, filter?: PlanFilter) => Promise<Result<number>>
	readonly get: (project: string, id: string) => Promise<Result<Plan>>
	readonly list: (project: string, filter?: PlanFilter) => Promise<Result<ReadonlyArray<Plan>>>
}
