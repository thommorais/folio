import type { Entry } from '@thom/folio-domain/core/domain/entry'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useContainer } from './container'
import { useLiveRecord } from './realtime/use-live-record'

type EntryState =
	| { readonly status: typeof Status.Idle }
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly entry: Entry }
	| { readonly status: typeof Status.Gone; readonly title: string }
	| { readonly status: typeof Status.Failed; readonly message: string }

const useEntry = (ref: string, slug: string): EntryState => {
	const { entries, live } = useContainer()

	const state = useLiveRecord<Entry>({
		load: () => entries.get(ref, slug),
		live: { source: live.entries.source, options: id => live.entries.options({ project: ref, filter: { id } }) },
		reload: id => entries.getById(ref, id),
		deps: [ref, slug],
		skip: !slug,
	})

	return state.status === Status.Ready ? { status: Status.Ready, entry: state.data } : state
}

const useEntryById = (ref: string, id: string): EntryState => {
	const { entries, live } = useContainer()

	const state = useLiveRecord<Entry>({
		load: () => entries.getById(ref, id),
		live: {
			source: live.entries.source,
			options: recordId => live.entries.options({ project: ref, filter: { id: recordId } }),
		},
		reload: recordId => entries.getById(ref, recordId),
		deps: [ref, id],
		skip: !id,
	})

	return state.status === Status.Ready ? { status: Status.Ready, entry: state.data } : state
}

export { useEntry, useEntryById }
