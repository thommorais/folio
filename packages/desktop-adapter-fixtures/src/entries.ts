import type { RecentRecord } from '@thom/desktop-core/domain/activity'
import { type Entry, entryHeadline } from '@thom/desktop-core/domain/entry'
import { EntriesError, type EntriesPort, type EntryDraft } from '@thom/desktop-core/ports/entries'
import { err, ok } from '@thom/safe-return'
import { hoursBefore } from './clock'
import { DEMO_PROJECTS } from './projects'
import { DEMO_TICKETS } from './tickets'

const entry = (
	id: string,
	kind: Entry['kind'],
	project: string,
	hoursAgo: number,
	body: string,
	ticket?: string,
	extra: Partial<Entry> = {},
): Entry => ({
	id,
	projectId: project,
	...(ticket ? { ticketId: ticket } : {}),
	kind,
	title: '',
	body,
	branch: '',
	pr: '',
	createdBy: '',
	tags: [],
	createdAt: hoursBefore(hoursAgo),
	updatedAt: hoursBefore(hoursAgo),
	updatedBy: 'demo',
	...extra,
})

const DEMO_ENTRIES: readonly Entry[] = [
	entry(
		'log-real-maps',
		'log',
		'folio',
		2,
		'Real maps in this workspace top out around 12 children, so ~40 is headroom enough. Revisit only if someone builds a map that big.',
		'how-dense-does-the-graph-get',
	),
	entry(
		'handoff-pagination',
		'handoff',
		'scenarios',
		3,
		'Next: fix the pagination test, then open the PR.',
		'ticket-with-a-handoff-note',
	),
	entry(
		'log-generated-maps',
		'log',
		'folio',
		4,
		'Generated maps at 10, 50 and 200 children. Up to ~40 the barycentre pass keeps edges nearly vertical. Past that the crossings win and it wants a proper Sugiyama ordering sweep.',
		'how-dense-does-the-graph-get',
	),
	entry('journal-search', 'journal', 'folio', 6, 'Search repository landed, benchmarks pending', undefined, {
		title: 'Search repository landed, benchmarks pending',
		slug: 'search-repository-landed',
		tags: ['search'],
		branch: 'feat/search',
		pr: '14',
		createdBy: 'Demo User',
	}),
	entry(
		'journal-fts5',
		'journal',
		'folio',
		30,
		'Chose SQLite FTS5 over a separate search service: one file, one query, no daemon.',
		undefined,
		{
			title: 'Chose SQLite FTS5 over a separate search service',
			slug: 'fts5-over-a-service',
			tags: ['decision'],
			createdBy: 'Demo User',
		},
	),
	entry(
		'doc-architecture',
		'doc',
		'folio',
		12,
		'Hexagonal. The domain has no dependencies, ports declare the contracts, and adapters implement them.\n\n## Ports and adapters\n\nThe application layer owns the use cases; adapters only translate.\n\n## Rules\n\nTwo rules keep it honest: adapters map infrastructure types at the boundary, and every use case authorises the call itself.',
		undefined,
		{ title: 'Architecture', slug: 'architecture', tags: ['architecture'], createdBy: 'Demo User' },
	),
	entry(
		'doc-permissions',
		'doc',
		'folio',
		20,
		'Every project has members with one of three roles: owner, editor and viewer.',
		undefined,
		{
			title: 'Permissions',
			slug: 'permissions',
			tags: ['architecture'],
			createdBy: 'Demo User',
		},
	),
	entry(
		'doc-tree-expansion',
		'doc',
		'folio',
		18,
		'Expansion is per project and keyed by ticket id, so a rename keeps the tree open.',
		'make-the-work-legible',
		{ title: 'Tree expansion state', slug: 'tree-expansion-state', tags: ['tree'], createdBy: 'Demo User' },
	),
]

const toRecent = (item: Entry): RecentRecord => {
	const project = DEMO_PROJECTS.find(candidate => candidate.id === item.projectId)
	const ticket = item.ticketId ? DEMO_TICKETS.find(candidate => candidate.id === item.ticketId) : undefined
	return {
		id: item.id,
		kind: item.kind,
		headline: entryHeadline(item),
		projectName: project?.name ?? item.projectId,
		...(project ? { projectSlug: project.slug } : {}),
		...(ticket ? { ticketTitle: ticket.title, ticketSlug: ticket.slug } : {}),
		...(item.slug === undefined ? {} : { slug: item.slug }),
		branch: item.branch,
		at: item.createdAt,
	}
}

const createFixtureEntries = (seed: readonly Entry[] = DEMO_ENTRIES): EntriesPort => {
	let entries = seed
	const save = (next: Entry): Entry => {
		entries = entries.map(entry => (entry.id === next.id ? next : entry))
		return next
	}

	return {
		create: async (project, draft: EntryDraft) => {
			const title = draft.title.trim()
			const now = new Date()
			if (draft.kind === 'log') {
				if ((draft.ticket === undefined) === (draft.plan === undefined) || draft.body.trim() === '') {
					return err(EntriesError.Unavailable)
				}
				const logged: Entry = {
					id: `log-${String(now.getTime())}-${String(entries.length)}`,
					projectId: project,
					kind: 'log',
					title,
					body: draft.body.trim(),
					branch: '',
					pr: '',
					createdBy: 'Demo User',
					tags: [...(draft.tags ?? [])],
					createdAt: now,
					updatedAt: now,
					...(draft.ticket === undefined ? {} : { ticketId: draft.ticket }),
					...(draft.plan === undefined ? {} : { planId: draft.plan }),
				}
				entries = [logged, ...entries]
				return ok(logged)
			}
			if (title === '') return err(EntriesError.Unavailable)
			const base =
				draft.slug ??
				title
					.toLowerCase()
					.replace(/[^a-z0-9]+/g, '-')
					.replace(/^-|-$/g, '')
			const slug = entries.some(item => item.projectId === project && item.kind === draft.kind && item.slug === base)
				? `${base}-2`
				: base
			const created: Entry = {
				id: `${draft.kind}-${slug}`,
				projectId: project,
				kind: draft.kind,
				slug,
				title,
				body: draft.body,
				branch: '',
				pr: '',
				createdBy: 'Demo User',
				tags: [...(draft.tags ?? [])],
				createdAt: now,
				updatedAt: now,
				...(draft.ticket === undefined ? {} : { ticketId: draft.ticket }),
				...(draft.plan === undefined ? {} : { planId: draft.plan }),
			}
			entries = [created, ...entries]
			return ok(created)
		},
		list: async (project, { kind, ticket, plan }) =>
			ok(
				entries.filter(
					item =>
						item.projectId === project &&
						(kind === undefined || item.kind === kind) &&
						(ticket === undefined || item.ticketId === ticket) &&
						(plan === undefined || item.planId === plan),
				),
			),
		forTicket: async (project, ticket) =>
			ok(entries.filter(item => item.projectId === project && item.ticketId === ticket)),
		save: async (project, reference, body) => {
			const found = entries.find(
				entry => entry.projectId === project && (entry.id === reference || entry.slug === reference),
			)
			return found ? ok(save({ ...found, body, updatedAt: new Date() })) : err(EntriesError.NotFound)
		},
		recent: async limit =>
			ok(
				[...entries]
					.sort((a, b) => b.createdAt.getTime() - a.createdAt.getTime())
					.slice(0, limit)
					.map(toRecent),
			),
	}
}

export { createFixtureEntries, DEMO_ENTRIES }
