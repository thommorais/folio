import type { Sort, PlanSortField } from './sort'
import type { Result } from '@thom/folio-domain/lib/result'
import type { Plan, PlanStatus } from '../domain/plan'

type PlanFilter = {
	readonly id?: string
	readonly sort?: Sort<PlanSortField>
	readonly ticketId?: string
	readonly status?: readonly PlanStatus[]
	readonly tags?: readonly string[]
	readonly search?: string
	readonly limit?: number
	readonly offset?: number
}

type PlanQuery = {
	readonly project: string
	readonly filter: PlanFilter
}

type PlansPort = {
	readonly count: (project: string, filter?: PlanFilter) => Promise<Result<number>>
	readonly get: (project: string, id: string) => Promise<Result<Plan>>
	readonly list: (project: string, filter?: PlanFilter) => Promise<Result<ReadonlyArray<Plan>>>
}

export type { PlanFilter, PlanQuery, PlansPort }
