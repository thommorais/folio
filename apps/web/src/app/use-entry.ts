import type { Entry } from '_/core/domain/entry'
import { Status } from '_/lib/async-status'
import { useProjectRef } from '_/routing/use-project-ref'
import { useContainer } from './container'
import { useLiveRecord } from './realtime/use-live-record'

type EntryState =
	| { readonly status: typeof Status.Idle }
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly entry: Entry }
	| { readonly status: typeof Status.Gone; readonly title: string }
	| { readonly status: typeof Status.Failed; readonly message: string }

const useEntry = (project: string, slug: string): EntryState => {
	const { entries, live } = useContainer()
	const ref = useProjectRef(project)

	const state = useLiveRecord<Entry>({
		load: () => entries.get(ref, slug),
		live: { source: live.entries.source, options: id => live.entries.options({ project: ref, filter: { id } }) },
		reload: id => entries.getById(ref, id),
		deps: [ref, slug],
		skip: !slug,
	})

	return state.status === Status.Ready ? { status: Status.Ready, entry: state.data } : state
}

export { useEntry }
