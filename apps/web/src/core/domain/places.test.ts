import { describe, expect, it } from 'vitest'
import type { Client, ClientId } from './client'
import type { Domain, DomainId } from './domain'
import { matchPlaces, PLACE_KIND } from './places'
import type { Project, ProjectId } from './project'

const client = (over: Partial<Client> = {}): Client =>
	({ id: 'c1' as ClientId, slug: 'acme', name: 'Acme', ...over }) as Client

const domain = (over: Partial<Domain> = {}): Domain =>
	({ id: 'd1' as DomainId, clientId: 'c1' as ClientId, slug: 'payments', name: 'Payments', ...over }) as Domain

const project = (over: Partial<Project> = {}): Project =>
	({ id: 'p1' as ProjectId, domainId: 'd1' as DomainId, slug: 'ledger', name: 'Ledger', ...over }) as Project

const catalog = {
	clients: [client(), client({ id: 'c2' as ClientId, slug: 'globex', name: 'Globex' })],
	domains: [
		domain(),
		domain({ id: 'd2' as DomainId, clientId: 'c2' as ClientId, slug: 'billing', name: 'Billing Platform' }),
	],
	projects: [
		project(),
		project({ id: 'p2' as ProjectId, domainId: 'd2' as DomainId, slug: 'invoices', name: 'Invoice Engine' }),
	],
}

describe('matchPlaces', () => {
	it('returns nothing for a blank term', () => {
		expect(matchPlaces('  ', catalog)).toEqual([])
	})

	it('matches a project by name and carries its client, domain and slug', () => {
		expect(matchPlaces('invoice', catalog)).toEqual([
			{
				kind: PLACE_KIND.PROJECT,
				id: 'p2',
				title: 'Invoice Engine',
				context: 'Globex / Billing Platform',
				client: 'globex',
				domain: 'billing',
				slug: 'invoices',
			},
		])
	})

	it('matches a domain by slug, ignoring case', () => {
		expect(matchPlaces('PAYM', catalog)).toEqual([
			{
				kind: PLACE_KIND.DOMAIN,
				id: 'd1',
				title: 'Payments',
				context: 'Acme',
				client: 'acme',
				domain: 'payments',
				slug: undefined,
			},
		])
	})

	it('lists domains before projects, then prefix matches before the rest', () => {
		const places = matchPlaces('l', {
			...catalog,
			projects: [
				project({ id: 'p3' as ProjectId, slug: 'cancel', name: 'Cancel' }),
				project({ id: 'p4' as ProjectId, slug: 'ledger', name: 'Ledger' }),
			],
		})

		expect(places.map(place => place.title)).toEqual(['Billing Platform', 'Ledger', 'Cancel'])
	})

	it('drops a project whose domain is not in the catalog', () => {
		const places = matchPlaces('ledger', { ...catalog, domains: [] })

		expect(places).toEqual([])
	})

	it('caps the result', () => {
		const projects = Array.from({ length: 12 }, (_, i) =>
			project({ id: `p${i}` as ProjectId, slug: `svc-${i}`, name: `Service ${i}` }),
		)

		expect(matchPlaces('service', { ...catalog, projects }, 5)).toHaveLength(5)
	})
})
