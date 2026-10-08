import type { Issue } from '_/core/domain/issue'
import { Status } from '_/lib/async-status'
import { useProjectRef } from '_/routing/use-project-ref'
import { useContainer } from './container'
import { useLiveRecord } from './realtime/use-live-record'

type IssueState =
	| { readonly status: typeof Status.Idle }
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly issue: Issue }
	| { readonly status: typeof Status.Gone; readonly title: string }
	| { readonly status: typeof Status.Failed; readonly message: string }

const useIssue = (project: string, slug: string): IssueState => {
	const { issues, live } = useContainer()
	const ref = useProjectRef(project)

	const state = useLiveRecord<Issue>({
		load: () => issues.get(ref, slug),
		live: { source: live.issues.issues.source, options: id => live.issues.issues.options({ project: ref, filter: { id } }) },
		reload: id => issues.getById(ref, id),
		deps: [ref, slug],
		skip: !slug,
	})

	return state.status === Status.Ready ? { status: Status.Ready, issue: state.data } : state
}

const useIssueById = (project: string, id: string): IssueState => {
	const { issues, live } = useContainer()
	const ref = useProjectRef(project)

	const state = useLiveRecord<Issue>({
		load: () => issues.getById(ref, id),
		live: { source: live.issues.issues.source, options: recordId => live.issues.issues.options({ project: ref, filter: { id: recordId } }) },
		reload: recordId => issues.getById(ref, recordId),
		deps: [ref, id],
		skip: !id,
	})

	return state.status === Status.Ready ? { status: Status.Ready, issue: state.data } : state
}

export { useIssue, useIssueById }
