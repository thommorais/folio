import type { Plan } from '@thom/folio-domain/core/domain/plan'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useContainer } from './container'
import { useLiveRecord } from './realtime/use-live-record'

type PlanState =
	| { readonly status: typeof Status.Idle }
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly plan: Plan }
	| { readonly status: typeof Status.Gone; readonly title: string }
	| { readonly status: typeof Status.Failed; readonly message: string }

const usePlan = (ref: string, id: string | undefined): PlanState => {
	const { plans, live } = useContainer()

	const state = useLiveRecord<Plan>({
		load: () => plans.get(ref, id ?? ''),
		live: { source: live.plans.source, options: recordId => live.plans.options({ project: ref, filter: { id: recordId } }) },
		deps: [ref, id],
		skip: !id,
	})

	return state.status === Status.Ready ? { status: Status.Ready, plan: state.data } : state
}

export { usePlan }
