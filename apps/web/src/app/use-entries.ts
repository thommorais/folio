import { useLiveCollection } from '@thom/pb/realtime'
import type { Entry } from '_/core/domain/entry'
import { sortEntries } from '_/core/domain/order'
import type { EntryFilter } from '_/core/ports/entries'
import { Status } from '_/lib/async-status'
import { useProjectRef } from '_/routing/use-project-ref'
import { useContainer } from './container'
import { useFilterKey } from './realtime/use-filter-key'
import { useSignaledList } from './realtime/use-signaled-list'

type EntriesState =
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly entries: readonly Entry[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

const useEntries = (project: string, filter?: EntryFilter): EntriesState => {
	const { entries, live } = useContainer()
	const ref = useProjectRef(project)
	const key = useFilterKey(filter)

	const current = JSON.parse(key) as EntryFilter | undefined

	const changes = useLiveCollection(live.entries.source, live.entries.options({ project: ref, filter: current ?? {} })).state

	const state = useSignaledList<Entry>({
		load: async () => {
			const result = await entries.list(ref, current)
			return result.success ? { ...result, value: sortEntries(result.value, current?.sort) } : result
		},
		deps: [ref, key, entries],
		signals: [changes],
	})

	return state.status === Status.Ready ? { status: Status.Ready, entries: state.data } : state
}

export { useEntries }
