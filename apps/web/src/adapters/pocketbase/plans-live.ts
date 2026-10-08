import type { Plan } from '_/core/domain/plan'
import type { Live } from '_/core/ports/live'
import type { PlanQuery } from '_/core/ports/plans'
import { Collections } from '_/pocketbase-types'
import { columns, toPlan } from './plans-adapter'
import type { Realtime } from './realtime'
import { sortExpr } from './sort'

const MAX_ROWS = 500

const createPlansLive = ({ client, connection }: Realtime): Live<Plan, PlanQuery> => ({
	source: { client, collection: Collections.JournPlans, map: toPlan, connection },
	options: ({ project, filter }) => ({
		filter: columns(project, filter),
		sort: sortExpr(filter.sort, '-created'),
		perPage: filter.limit ?? MAX_ROWS,
	}),
})

export { createPlansLive }
