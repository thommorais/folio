import type { IssueSignals } from '_/core/ports/issues'
import { Collections } from '_/pocketbase-types'
import { columns } from './issues-adapter'
import type { Realtime } from './realtime'

const createIssueSignals = ({ client, connection }: Realtime): IssueSignals => ({
	issues: {
		source: { client, collection: Collections.JournIssues, map: record => record, connection },
		options: ({ project, filter }) => ({ filter: columns(project, filter), sort: '-updated', perPage: 1 }),
	},
	links: {
		source: { client, collection: Collections.JournIssueLinks, map: record => record, connection },
		options: () => ({ sort: '-updated', perPage: 1 }),
	},
})

export { createIssueSignals }
