import { projectId } from '@thom/folio-domain/core/domain/project'
import { SEARCH_KIND, SEARCH_KINDS, type SearchHit } from '@thom/folio-domain/core/ports/search'
import { describe, expect, it } from 'vitest'
import { hitRoute } from './hit-route'

const aHit = (kind: SearchHit['kind'], slug: string): SearchHit => ({
	kind,
	id: 'rec1',
	projectId: projectId('p1'),
	projectSlug: 'folio',
	clientSlug: 'acme',
	domainSlug: 'web',
	slug,
	title: 'A hit',
	snippet: '',
	tags: [],
	createdAt: new Date(0),
})

const scope = { client: 'acme', domain: 'web', slug: 'folio' }

describe('hitRoute', () => {
	it('opens an ADR in the decision sheet by its number', () => {
		expect(hitRoute(aHit(SEARCH_KIND.ADR, '7'))).toEqual({
			to: '/$client/$domain/$slug/decisions/$number',
			params: { ...scope, number: '7' },
		})
	})

	it('opens knowledge at the top level, outside any project', () => {
		expect(hitRoute(aHit(SEARCH_KIND.KNOWLEDGE, 'realtime-on-railway'))).toEqual({
			to: '/knowledge/$note',
			params: { note: 'realtime-on-railway' },
		})
	})

	it('opens a plan by its id and a ticket by its slug', () => {
		expect(hitRoute(aHit(SEARCH_KIND.PLAN, ''))).toEqual({
			to: '/$client/$domain/$slug/plans/$plan',
			params: { ...scope, plan: 'rec1' },
		})
		expect(hitRoute(aHit(SEARCH_KIND.TICKET, 'tree-or-graph'))).toEqual({
			to: '/$client/$domain/$slug/tickets/$ticket',
			params: { ...scope, ticket: 'tree-or-graph' },
		})
	})

	it('opens docs and journal entries on the entry route', () => {
		for (const kind of [SEARCH_KIND.DOC, SEARCH_KIND.JOURNAL]) {
			expect(hitRoute(aHit(kind, 'notes'))).toEqual({
				to: '/$client/$domain/$slug/journal/$entry',
				params: { ...scope, entry: 'notes' },
			})
		}
	})
})

describe('palette order', () => {
	it('lists decisions right after knowledge', () => {
		expect(SEARCH_KINDS.indexOf(SEARCH_KIND.ADR)).toBe(SEARCH_KINDS.indexOf(SEARCH_KIND.KNOWLEDGE) + 1)
	})
})
