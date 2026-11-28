import type { Interview } from '@thom/folio-domain/core/domain/interview'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useContainer } from './container'
import { useLiveRecord } from './realtime/use-live-record'

type InterviewState =
	| { readonly status: typeof Status.Idle }
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly interview: Interview }
	| { readonly status: typeof Status.Gone; readonly title: string }
	| { readonly status: typeof Status.Failed; readonly message: string }

const useInterview = (issueId: string): InterviewState => {
	const { interviews, live } = useContainer()

	const state = useLiveRecord<Interview>({
		load: () => interviews.current(issueId),
		live: live.interviews,
		reload: () => interviews.current(issueId),
		titleOf: interview => interview.topic,
		deps: [issueId, interviews],
		skip: !issueId,
	})

	return state.status === Status.Ready ? { status: Status.Ready, interview: state.data } : state
}

export { useInterview }
