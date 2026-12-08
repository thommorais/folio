import type { RecentRecord } from '@thom/desktop-core/domain/activity'
import type { Entry } from '@thom/desktop-core/domain/entry'
import type { EntriesPort } from '@thom/desktop-core/ports/entries'
import { ok } from '@thom/safe-return'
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
	entry('journal-search', 'journal', 'folio', 6, 'Search repository landed, benchmarks pending'),
]

const toRecent = (item: Entry): RecentRecord => ({
	id: item.id,
	kind: item.kind,
	headline: item.body.split('\n')[0] ?? '',
	projectName: DEMO_PROJECTS.find(project => project.id === item.projectId)?.name ?? item.projectId,
	...(item.ticketId
		? { ticketTitle: DEMO_TICKETS.find(ticket => ticket.id === item.ticketId)?.title ?? item.ticketId }
		: {}),
	branch: item.branch,
	at: item.createdAt,
})

const createFixtureEntries = (entries: readonly Entry[] = DEMO_ENTRIES): EntriesPort => ({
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
	recent: async limit =>
		ok(
			[...entries]
				.sort((a, b) => b.createdAt.getTime() - a.createdAt.getTime())
				.slice(0, limit)
				.map(toRecent),
		),
})

export { createFixtureEntries, DEMO_ENTRIES }
