import { useLiveCollection } from '@thom/pb/realtime'
import { useMemo } from 'react'
import { needsYou, type NeedsYouItem, type NeedsYouSources, type ReviewRequest } from '@thom/folio-domain/core/domain/needs-you'
import type { VerifyRun } from '@thom/folio-domain/core/domain/verify-run'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useContainer } from './container'
import { useReviews } from './use-reviews'
import { useRuns } from './use-runs'
import { useSignaled } from './realtime/use-signaled-list'

type NeedsYouState =
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly items: readonly NeedsYouItem[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

const NO_RUNS: readonly VerifyRun[] = []
const NO_REVIEWS: readonly ReviewRequest[] = []

const useNeedsYou = (): NeedsYouState => {
	const { needsYou: port, live } = useContainer()
	const signals = live.needsYou

	const interviews = useLiveCollection(signals.interviews.source, signals.interviews.options()).state
	const handoffs = useLiveCollection(signals.handoffs.source, signals.handoffs.options()).state
	const issues = useLiveCollection(signals.issues.source, signals.issues.options()).state
	const threads = useLiveCollection(signals.threads.source, signals.threads.options()).state
	const docs = useLiveCollection(signals.docs.source, signals.docs.options()).state

	const state = useSignaled<NeedsYouSources>({
		load: () => port.list(),
		deps: [port],
		signals: [interviews, handoffs, issues, threads, docs],
	})
	const runs = useRuns()
	const reviews = useReviews()

	const sources = state.status === Status.Ready ? state.data : undefined
	const runList = runs.status === Status.Idle ? NO_RUNS : runs.status === Status.Ready ? runs.runs : undefined
	const reviewList =
		reviews.status === Status.Idle ? NO_REVIEWS : reviews.status === Status.Ready ? reviews.reviews : undefined
	const items = useMemo(
		() => (sources && runList && reviewList ? needsYou(sources, runList, reviewList) : undefined),
		[sources, runList, reviewList],
	)

	if (state.status === Status.Failed) return state
	if (runs.status === Status.Failed) return runs
	if (reviews.status === Status.Failed) return reviews
	return items ? { status: Status.Ready, items } : { status: Status.Loading }
}

export { useNeedsYou }
export type { NeedsYouState }
