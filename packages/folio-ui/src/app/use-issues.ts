import { useLiveCollection } from '@thom/pb/realtime'
import type { Issue } from '@thom/folio-domain/core/domain/issue'
import { sortIssues } from '@thom/folio-domain/core/domain/order'
import type { IssueFilter } from '@thom/folio-domain/core/ports/issues'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useContainer } from './container'
import { FILTER_DEBOUNCE_MS, useDebouncedFilterKey } from './realtime/use-filter-key'
import { useSignaledList } from './realtime/use-signaled-list'

type IssuesState =
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly issues: readonly Issue[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

type IssuesOptions = {
	readonly skip?: boolean
}

const useIssues = (ref: string, filter?: IssueFilter, { skip = false }: IssuesOptions = {}): IssuesState => {
	const { issues, live } = useContainer()
	const key = useDebouncedFilterKey(filter, FILTER_DEBOUNCE_MS)

	const current = JSON.parse(key) as IssueFilter | undefined

	const changes = useLiveCollection(live.issues.issues.source, { ...live.issues.issues.options({ project: ref, filter: current ?? {} }), skip }).state
	const links = useLiveCollection(live.issues.links.source, { ...live.issues.links.options({ project: ref }), skip }).state

	const state = useSignaledList<Issue>({
		load: async () => {
			const result = await issues.list(ref, current)
			return result.success ? { ...result, value: sortIssues(result.value, current?.sort, current?.kind) } : result
		},
		deps: [ref, key, issues],
		signals: [changes, links],
	})

	return state.status === Status.Ready ? { status: Status.Ready, issues: state.data } : state
}

export { useIssues }
