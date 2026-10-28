import { useLiveCollection } from '@thom/pb/realtime'
import type { FeedbackItem } from '@thom/folio-domain/core/domain/feedback'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useContainer } from './container'
import { useSignaledList } from './realtime/use-signaled-list'

type FeedbackState =
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly items: readonly FeedbackItem[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

const useFeedback = (ref: string, dismissed: boolean): FeedbackState => {
	const { feedback, live } = useContainer()

	const threads = useLiveCollection(live.feedback.threads.source, live.feedback.threads.options(ref)).state
	const docs = useLiveCollection(live.feedback.docs.source, live.feedback.docs.options(ref)).state

	const state = useSignaledList<FeedbackItem>({
		load: () => feedback.list(ref, { dismissed }),
		deps: [ref, dismissed, feedback],
		signals: [threads, docs],
	})

	return state.status === Status.Ready ? { status: Status.Ready, items: state.data } : state
}

export { useFeedback }
