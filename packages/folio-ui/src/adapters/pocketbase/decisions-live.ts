import type { ChangeSignal } from '@thom/folio-domain/core/ports/live'
import { filterFor } from '@thom/pb/filter-builder'
import { DECISIONS } from './decisions-adapter'
import { projectClauses } from './project-clauses'
import type { Realtime } from './realtime'

type ProjectColumns = {
	'project.slug': string
	'project.domain.slug': string
	'project.domain.client.slug': string
}

const createDecisionSignal = ({ client, connection }: Realtime): ChangeSignal<string> => ({
	source: { client, collection: DECISIONS, map: record => record, connection },
	options: project => ({
		filter: filterFor<ProjectColumns>()([...projectClauses(project)]),
		sort: '-updated',
		perPage: 1,
	}),
})

export { createDecisionSignal }
