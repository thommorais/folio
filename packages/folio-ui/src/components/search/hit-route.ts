import { SEARCH_KIND, type SearchHit } from '@thom/folio-domain/core/ports/search'

const hitRoute = (hit: SearchHit) => {
	if (hit.kind === SEARCH_KIND.KNOWLEDGE) {
		return { to: '/knowledge/$note', params: { note: hit.slug } } as const
	}

	const scope = { client: hit.clientSlug, domain: hit.domainSlug, slug: hit.projectSlug }

	switch (hit.kind) {
		case SEARCH_KIND.PLAN:
			return { to: '/$client/$domain/$slug/plans/$plan', params: { ...scope, plan: hit.id } } as const
		case SEARCH_KIND.ADR:
			return { to: '/$client/$domain/$slug/decisions/$number', params: { ...scope, number: hit.slug } } as const
		case SEARCH_KIND.TICKET:
			return { to: '/$client/$domain/$slug/tickets/$ticket', params: { ...scope, ticket: hit.slug } } as const
		default:
			return { to: '/$client/$domain/$slug/journal/$entry', params: { ...scope, entry: hit.slug } } as const
	}
}

export { hitRoute }
