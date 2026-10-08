import type { Signal } from '_/core/ports/live'
import { COLLECTION } from './knowledge-adapter'
import type { Realtime } from './realtime'

const createKnowledgeSignal = ({ client, connection }: Realtime): Signal<void> => ({
	source: { client, collection: COLLECTION, map: record => record, connection },
	options: () => ({ sort: '-updated', perPage: 1 }),
})

export { createKnowledgeSignal }
