import type { EntryQuery } from '_/core/ports/entries'
import type { Signal } from '_/core/ports/live'
import { Collections } from '_/pocketbase-types'
import { columns } from './entries-adapter'
import type { Realtime } from './realtime'

const createEntrySignal = ({ client, connection }: Realtime): Signal<EntryQuery> => ({
	source: { client, collection: Collections.JournEntries, map: record => record, connection },
	options: ({ project, filter }) => ({ filter: columns(project, filter), sort: '-updated', perPage: 1 }),
})

export { createEntrySignal }
