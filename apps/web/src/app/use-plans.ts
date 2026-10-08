import { useLiveCollection } from '@thom/pb/realtime'
import { sortPlans } from '_/core/domain/order'
import type { Plan } from '_/core/domain/plan'
import type { PlanFilter } from '_/core/ports/plans'
import { Status } from '_/lib/async-status'
import { useProjectRef } from '_/routing/use-project-ref'
import { useContainer } from './container'
import { toAsyncState } from './realtime/live-state'

type PlansState =
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly plans: readonly Plan[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

const usePlans = (project: string, filter: PlanFilter = {}): PlansState => {
	const { live } = useContainer()
	const ref = useProjectRef(project)
	const state = toAsyncState(useLiveCollection(live.plans.source, live.plans.options({ project: ref, filter })).state)

	return state.status === Status.Ready ? { status: Status.Ready, plans: sortPlans(state.data, filter.sort) } : state
}

export { usePlans }
