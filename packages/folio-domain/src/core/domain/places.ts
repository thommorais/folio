import type { Client } from './client'
import type { Domain } from './domain'
import type { Project } from './project'

const PLACE_KIND = {
	DOMAIN: 'domain',
	PROJECT: 'project',
} as const

type PlaceKind = (typeof PLACE_KIND)[keyof typeof PLACE_KIND]

type Place = {
	readonly kind: PlaceKind
	readonly id: string
	readonly title: string
	readonly context: string
	readonly client: string
	readonly domain: string
	readonly slug: string | undefined
}

type PlaceCatalog = {
	readonly clients: readonly Client[]
	readonly domains: readonly Domain[]
	readonly projects: readonly Project[]
}

const DEFAULT_LIMIT = 8

type Candidate = { readonly place: Place; readonly rank: number }

const rankOf = (term: string, name: string, slug: string): number | undefined => {
	const fields = [name.toLowerCase(), slug.toLowerCase()]
	if (fields.some(field => field.startsWith(term))) return 0
	if (fields.some(field => field.includes(term))) return 1
	return undefined
}

const byRank = (candidates: readonly Candidate[]): Place[] =>
	[...candidates].sort((a, b) => a.rank - b.rank).map(candidate => candidate.place)

const matchPlaces = (text: string, catalog: PlaceCatalog, limit = DEFAULT_LIMIT): Place[] => {
	const term = text.trim().toLowerCase()
	if (term === '') return []

	const clients = new Map(catalog.clients.map(client => [client.id, client]))
	const domains = new Map(catalog.domains.map(domain => [domain.id, domain]))

	const domainCandidates: Candidate[] = []
	for (const domain of catalog.domains) {
		const client = clients.get(domain.clientId)
		const rank = rankOf(term, domain.name, domain.slug)
		if (!client || rank === undefined) continue

		domainCandidates.push({
			rank,
			place: {
				kind: PLACE_KIND.DOMAIN,
				id: domain.id,
				title: domain.name,
				context: client.name,
				client: client.slug,
				domain: domain.slug,
				slug: undefined,
			},
		})
	}

	const projectCandidates: Candidate[] = []
	for (const project of catalog.projects) {
		const domain = domains.get(project.domainId)
		const client = domain && clients.get(domain.clientId)
		const rank = rankOf(term, project.name, project.slug)
		if (!domain || !client || rank === undefined) continue

		projectCandidates.push({
			rank,
			place: {
				kind: PLACE_KIND.PROJECT,
				id: project.id,
				title: project.name,
				context: `${client.name} / ${domain.name}`,
				client: client.slug,
				domain: domain.slug,
				slug: project.slug,
			},
		})
	}

	return [...byRank(domainCandidates), ...byRank(projectCandidates)].slice(0, limit)
}

export { matchPlaces, PLACE_KIND }
export type { Place, PlaceCatalog, PlaceKind }
