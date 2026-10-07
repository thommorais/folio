import type { Issue } from '_/core/domain/issue'
import { useLiveRecord } from './realtime/use-live-record'
import { useContainer } from './container'
import { useProjectRef } from '_/routing/use-project-ref'
import { Status } from '_/lib/async-status'

type IssueState =
	| { readonly status: typeof Status.Idle }
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly issue: Issue }
	| { readonly status: typeof Status.Gone; readonly title: string }
	| { readonly status: typeof Status.Failed; readonly message: string }

export const useIssue = (project: string, slug: string): IssueState => {
	const { issues, connection } = useContainer()
	const ref = useProjectRef(project)

	const state = useLiveRecord<Issue>({
		load: () => issues.get(ref, slug),
		subscribe: (id, onChange, onGone) => issues.subscribeToRecord(ref, id, onChange, onGone),
		connection,
		deps: [ref, slug],
		skip: !slug,
	})

	return state.status === Status.Ready ? { status: Status.Ready, issue: state.data } : state
}

export const useIssueById = (project: string, id: string): IssueState => {
	const { issues, connection } = useContainer()
	const ref = useProjectRef(project)

	const state = useLiveRecord<Issue>({
		load: () => issues.getById(ref, id),
		subscribe: (recordId, onChange, onGone) => issues.subscribeToRecord(ref, recordId, onChange, onGone),
		connection,
		deps: [ref, id],
		skip: !id,
	})

	return state.status === Status.Ready ? { status: Status.Ready, issue: state.data } : state
}
