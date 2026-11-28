import { useLiveCollection } from '@thom/pb/realtime'
import type { Knowledge } from '@thom/folio-domain/core/ports/knowledge'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useContainer } from './container'
import { useLiveRecord } from './realtime/use-live-record'
import { useSignaledList } from './realtime/use-signaled-list'

type ListState =
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly notes: readonly Knowledge[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

type NoteState =
	| { readonly status: typeof Status.Idle }
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly note: Knowledge }
	| { readonly status: typeof Status.Gone; readonly title: string }
	| { readonly status: typeof Status.Failed; readonly message: string }

const useKnowledgeList = (text: string): ListState => {
	const { knowledge, live } = useContainer()
	const changes = useLiveCollection(live.knowledge.list.source, live.knowledge.list.options()).state

	const state = useSignaledList<Knowledge>({
		load: () => knowledge.list({ text }),
		deps: [knowledge, text],
		signals: [changes],
	})

	return state.status === Status.Ready ? { status: Status.Ready, notes: state.data } : state
}

const useKnowledge = (ref: string): NoteState => {
	const { knowledge, live } = useContainer()

	const state = useLiveRecord<Knowledge>({
		load: () => knowledge.get(ref),
		live: live.knowledge.record,
		deps: [knowledge, ref],
	})

	return state.status === Status.Ready ? { status: Status.Ready, note: state.data } : state
}

export { useKnowledge, useKnowledgeList }
