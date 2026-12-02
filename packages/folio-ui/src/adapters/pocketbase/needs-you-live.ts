import type { ChangeSignal } from '@thom/folio-domain/core/ports/live'
import { filterFor } from '@thom/pb/filter-builder'
import { Collections } from '@thom/folio-ui/pocketbase-types'
import { DOCS, THREADS } from './feedback-adapter'
import { COLLECTION as INTERVIEWS } from './interviews-adapter'
import type { Realtime } from './realtime'

type NeedsYouSignals = {
	readonly interviews: ChangeSignal<void>
	readonly handoffs: ChangeSignal<void>
	readonly issues: ChangeSignal<void>
	readonly threads: ChangeSignal<void>
	readonly docs: ChangeSignal<void>
}

type Filter = ReturnType<ReturnType<typeof filterFor<{ kind: string }>>>

const HANDOFFS = filterFor<{ kind: string }>()([{ field: 'kind', comparator: 'eq', value: 'handoff' }])

const signal = ({ client, connection }: Realtime, collection: string, filter?: Filter): ChangeSignal<void> => ({
	source: { client, collection, map: record => record, connection },
	options: () => ({ filter, sort: '-updated', perPage: 1 }),
})

const createNeedsYouSignals = (realtime: Realtime): NeedsYouSignals => ({
	interviews: signal(realtime, INTERVIEWS),
	handoffs: signal(realtime, Collections.JournEntries, HANDOFFS),
	issues: signal(realtime, Collections.JournIssues),
	threads: signal(realtime, THREADS),
	docs: signal(realtime, DOCS),
})

export { createNeedsYouSignals }
export type { NeedsYouSignals }
