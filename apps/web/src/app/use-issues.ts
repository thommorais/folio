import { useLiveCollection } from '@thom/pb/realtime'
import type { Issue } from '_/core/domain/issue'
import { sortIssues } from '_/core/domain/order'
import type { IssueFilter } from '_/core/ports/issues'
import { Status } from '_/lib/async-status'
import { useProjectRef } from '_/routing/use-project-ref'
import { useContainer } from './container'
import { useFilterKey } from './realtime/use-filter-key'
import { useSignaledList } from './realtime/use-signaled-list'

type IssuesState =
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly issues: readonly Issue[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

const useIssues = (project: string, filter?: IssueFilter): IssuesState => {
	const { issues, live } = useContainer()
	const ref = useProjectRef(project)
	const key = useFilterKey(filter)

	const current = JSON.parse(key) as IssueFilter | undefined

	const changes = useLiveCollection(live.issues.issues.source, live.issues.issues.options({ project: ref, filter: current ?? {} })).state
	const links = useLiveCollection(live.issues.links.source, live.issues.links.options()).state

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
