import { foldUpdates } from '_/adapters/pocketbase/fold-updates'
import type { Plan } from '_/core/domain/plan'
import { sortPlans } from '_/core/domain/order'
import type { PlanFilter } from '_/core/ports/plans'
import { useFilterKey } from './realtime/use-filter-key'
import { useLiveList } from './realtime/use-live-list'
import { useContainer } from './container'
import { useProjectRef } from '_/routing/use-project-ref'
import { Status } from '_/lib/async-status'

type PlansState =
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly plans: readonly Plan[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

export const usePlans = (project: string, filter?: PlanFilter): PlansState => {
	const { plans, connection } = useContainer()
	const ref = useProjectRef(project)
	const key = useFilterKey(filter)

	const current = JSON.parse(key) as PlanFilter | undefined

	const state = useLiveList<Plan>({
		load: async () => {
			const result = await plans.list(ref, current)
			return result.success ? { ...result, value: sortPlans(result.value, current?.sort) } : result
		},
		subscribe: update => plans.subscribeToList(ref, update, current),
		fold: (rows, row, action) => sortPlans(foldUpdates(rows, row, action), current?.sort),
		connection,
		deps: [ref, key, plans],
	})

	return state.status === Status.Ready ? { status: Status.Ready, plans: state.data } : state
}
