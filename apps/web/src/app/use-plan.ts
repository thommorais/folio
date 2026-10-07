import type { Plan } from '_/core/domain/plan'
import { useLiveRecord } from './realtime/use-live-record'
import { useContainer } from './container'
import { useProjectRef } from '_/routing/use-project-ref'
import { Status } from '_/lib/async-status'

type PlanState =
	| { readonly status: typeof Status.Idle }
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly plan: Plan }
	| { readonly status: typeof Status.Gone; readonly title: string }
	| { readonly status: typeof Status.Failed; readonly message: string }

export const usePlan = (project: string, id: string | undefined): PlanState => {
	const { plans, connection } = useContainer()
	const ref = useProjectRef(project)

	const state = useLiveRecord<Plan>({
		load: () => plans.get(ref, id ?? ''),
		subscribe: (recordId, onChange, onGone) => plans.subscribeToRecord(ref, recordId, onChange, onGone),
		connection,
		deps: [ref, id],
		skip: !id,
	})

	return state.status === Status.Ready ? { status: Status.Ready, plan: state.data } : state
}
