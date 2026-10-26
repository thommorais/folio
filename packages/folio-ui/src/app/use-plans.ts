import { useLiveCollection } from '@thom/pb/realtime'
import { sortPlans } from '@thom/folio-domain/core/domain/order'
import type { Plan } from '@thom/folio-domain/core/domain/plan'
import type { PlanFilter } from '@thom/folio-domain/core/ports/plans'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useContainer } from './container'
import { toAsyncState } from './realtime/live-state'

type PlansState =
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly plans: readonly Plan[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

const usePlans = (ref: string, filter: PlanFilter = {}): PlansState => {
	const { live } = useContainer()
	const state = toAsyncState(useLiveCollection(live.plans.source, live.plans.options({ project: ref, filter })).state)

	return state.status === Status.Ready ? { status: Status.Ready, plans: sortPlans(state.data, filter.sort) } : state
}

export { usePlans }
