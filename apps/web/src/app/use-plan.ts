import type { Plan } from '_/core/domain/plan'
import { Status } from '_/lib/async-status'
import { useProjectRef } from '_/routing/use-project-ref'
import { useContainer } from './container'
import { useLiveRecord } from './realtime/use-live-record'

type PlanState =
	| { readonly status: typeof Status.Idle }
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly plan: Plan }
	| { readonly status: typeof Status.Gone; readonly title: string }
	| { readonly status: typeof Status.Failed; readonly message: string }

const usePlan = (project: string, id: string | undefined): PlanState => {
	const { plans, live } = useContainer()
	const ref = useProjectRef(project)

	const state = useLiveRecord<Plan>({
		load: () => plans.get(ref, id ?? ''),
		live: { source: live.plans.source, options: recordId => live.plans.options({ project: ref, filter: { id: recordId } }) },
		deps: [ref, id],
		skip: !id,
	})

	return state.status === Status.Ready ? { status: Status.Ready, plan: state.data } : state
}

export { usePlan }
