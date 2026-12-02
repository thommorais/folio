import { useLiveCollection } from '@thom/pb/realtime'
import { needsYou, type NeedsYouItem } from '@thom/folio-domain/core/domain/needs-you'
import { Status } from '@thom/folio-domain/lib/async-status'
import { ok } from '@thom/folio-domain/lib/result'
import { useContainer } from './container'
import { useSignaled } from './realtime/use-signaled-list'

type NeedsYouState =
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly items: readonly NeedsYouItem[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

const useNeedsYou = (): NeedsYouState => {
	const { needsYou: port, live } = useContainer()
	const signals = live.needsYou

	const interviews = useLiveCollection(signals.interviews.source, signals.interviews.options()).state
	const handoffs = useLiveCollection(signals.handoffs.source, signals.handoffs.options()).state
	const issues = useLiveCollection(signals.issues.source, signals.issues.options()).state
	const threads = useLiveCollection(signals.threads.source, signals.threads.options()).state
	const docs = useLiveCollection(signals.docs.source, signals.docs.options()).state

	const state = useSignaled<readonly NeedsYouItem[]>({
		load: async () => {
			const sources = await port.list()
			return sources.success ? ok(needsYou(sources.value)) : sources
		},
		deps: [port],
		signals: [interviews, handoffs, issues, threads, docs],
	})

	return state.status === Status.Ready ? { status: Status.Ready, items: state.data } : state
}

export { useNeedsYou }
export type { NeedsYouState }
