import {
	isTerminal,
	type Priority,
	type Ticket,
	type TicketStatus,
	type Wayfinder,
} from '@thom/desktop-core/domain/ticket'
import { TicketsError, type TicketsPort } from '@thom/desktop-core/ports/tickets'
import { err, ok } from '@thom/safe-return'
import { hoursBefore } from './clock'
import { freeSlug, slugOf } from './slug'

type TicketSeed = {
	readonly slug: string
	readonly title: string
	readonly status: TicketStatus
	readonly priority: Priority
	readonly parent?: string
	readonly hoursAgo: number
	readonly project?: string
	readonly wayfinder?: Wayfinder
	readonly plan?: string
	readonly tags?: readonly string[]
	readonly body?: string
	readonly archived?: boolean
	readonly checks?: { readonly passed: number; readonly failed: number }
}

const SEEDS: readonly TicketSeed[] = [
	{
		slug: 'make-the-work-legible',
		title: 'Make the work legible',
		status: 'in_progress',
		priority: 'high',
		hoursAgo: 3,
		plan: 'make-the-work-legible',
	},
	{
		slug: 'plan-the-graph-view',
		checks: { passed: 9, failed: 0 },
		title: 'Plan the graph view',
		status: 'in_progress',
		priority: 'high',
		parent: 'make-the-work-legible',
		hoursAgo: 3,
		plan: 'make-the-work-legible',
	},
	{
		slug: 'decide-what-the-view-shows',
		title: 'Decide what the view shows',
		status: 'done',
		priority: 'high',
		parent: 'plan-the-graph-view',
		hoursAgo: 30,
	},
	{
		slug: 'how-dense-does-the-graph-get',
		checks: { passed: 2, failed: 1 },
		title: 'How dense does the graph get',
		status: 'in_progress',
		priority: 'medium',
		parent: 'plan-the-graph-view',
		hoursAgo: 2,
		wayfinder: 'research',
		tags: ['design', 'spike'],
		body: 'A hand-rolled layout is fine for a map with a dozen children and useless at two hundred. Find where it stops being readable before committing to no layout library.',
	},
	{
		slug: 'prototype-the-rail',
		title: 'Prototype the rail',
		status: 'open',
		priority: 'medium',
		parent: 'plan-the-graph-view',
		hoursAgo: 50,
	},
	{
		slug: 'embed-a-graph-library',
		title: 'Embed a graph library',
		status: 'cancelled',
		priority: 'low',
		parent: 'plan-the-graph-view',
		hoursAgo: 70,
	},
	{
		slug: 'rank-the-graph-by-longest-path',
		title: 'Rank the graph by longest path',
		status: 'done',
		priority: 'high',
		parent: 'make-the-work-legible',
		hoursAgo: 26,
	},
	{
		slug: 'order-each-rank-by-barycentre',
		title: 'Order each rank by barycentre',
		status: 'done',
		priority: 'medium',
		parent: 'make-the-work-legible',
		hoursAgo: 25,
	},
	{
		slug: 'give-each-wayfinder-type-its-own-node-shape',
		title: 'Give each wayfinder type its own node shape',
		status: 'in_progress',
		priority: 'high',
		parent: 'make-the-work-legible',
		hoursAgo: 5,
	},
	{
		slug: 'dim-everything-off-the-hovered-nodes-path',
		title: "Dim everything off the hovered node's path",
		status: 'open',
		priority: 'medium',
		parent: 'make-the-work-legible',
		hoursAgo: 48,
	},
	{
		slug: 'keep-the-grouped-list-as-the-fallback',
		title: 'Keep the grouped list as the fallback',
		status: 'open',
		priority: 'low',
		parent: 'make-the-work-legible',
		hoursAgo: 48,
	},
	{
		slug: 'draw-the-edges',
		title: 'Draw the edges',
		status: 'open',
		priority: 'high',
		parent: 'make-the-work-legible',
		hoursAgo: 48,
	},
	{
		slug: 'ship-the-wayfinder-view',
		title: 'Ship the wayfinder view',
		status: 'open',
		priority: 'medium',
		parent: 'make-the-work-legible',
		hoursAgo: 48,
	},
	{
		slug: 'make-the-graph-keyboard-navigable',
		title: 'Make the graph keyboard navigable',
		status: 'blocked',
		priority: 'medium',
		parent: 'make-the-work-legible',
		hoursAgo: 20,
	},
	{
		slug: 'search-ranking-ignores-recency',
		title: 'Search ranking ignores recency',
		status: 'in_progress',
		priority: 'high',
		hoursAgo: 8,
		plan: 'search-repository',
	},
	{
		slug: 'ticket-with-a-handoff-note',
		title: 'Ticket with a handoff note',
		status: 'in_progress',
		priority: 'medium',
		hoursAgo: 2,
		project: 'scenarios',
	},
]

const toTicket = (seed: TicketSeed): Ticket => ({
	id: seed.slug,
	slug: seed.slug,
	projectId: seed.project ?? 'folio',
	title: seed.title,
	body: seed.body ?? '',
	status: seed.status,
	priority: seed.priority,
	...(seed.parent ? { parentId: seed.parent } : {}),
	...(seed.wayfinder ? { wayfinder: seed.wayfinder } : {}),
	...(seed.plan ? { planId: seed.plan } : {}),
	...(seed.checks ? { verify: { runId: seed.slug, at: new Date(0), ...seed.checks } } : {}),
	dependsOn: [],
	relatedTo: [],
	tags: seed.tags ?? [],
	note: '',
	resolution: '',
	assignee: '',
	archived: seed.archived ?? false,
	createdAt: hoursBefore(seed.hoursAgo + 24),
	updatedAt: hoursBefore(seed.hoursAgo),
	...(seed.status === 'open' ? {} : { startedAt: hoursBefore(seed.hoursAgo + 20) }),
	...(isTerminal(seed.status) ? { closedAt: hoursBefore(seed.hoursAgo) } : {}),
	updatedBy: 'demo',
	...(seed.archived ? { archivedAt: hoursBefore(seed.hoursAgo), archivedBy: 'demo' } : {}),
})

const DEMO_TICKETS: readonly Ticket[] = SEEDS.map(toTicket)

const TITLE_MAX = 200

const createFixtureTickets = (seed: readonly Ticket[] = DEMO_TICKETS): TicketsPort => {
	let tickets = seed
	const find = (project: string, slug: string) =>
		tickets.find(ticket => ticket.projectId === project && ticket.slug === slug)
	const save = (next: Ticket): Ticket => {
		tickets = tickets.map(ticket => (ticket.id === next.id ? next : ticket))
		return next
	}

	return {
		list: async (project, { includeArchived }) =>
			ok(tickets.filter(ticket => ticket.projectId === project && (includeArchived || !ticket.archived))),
		get: async (project, slug) => {
			const found = find(project, slug)
			return found ? ok(found) : err(TicketsError.NotFound)
		},
		create: async (project, draft) => {
			const title = draft.title.trim()
			const base = slugOf(title)
			if (base === '' || title.length > TITLE_MAX) return err(TicketsError.Invalid)
			const slug = freeSlug(base, new Set(tickets.filter(item => item.projectId === project).map(item => item.slug)))
			const now = new Date()
			const created: Ticket = {
				id: `${project}/${slug}`,
				slug,
				projectId: project,
				title,
				body: draft.body.trim(),
				status: 'open',
				priority: draft.priority,
				...(draft.size ? { size: draft.size } : {}),
				...(draft.parent ? { parentId: draft.parent } : {}),
				...(draft.plan ? { planId: draft.plan } : {}),
				dependsOn: [],
				relatedTo: [],
				tags: draft.tags ?? [],
				note: draft.note ?? '',
				resolution: '',
				assignee: draft.assignee ?? '',
				...(draft.dueDate ? { dueDate: new Date(draft.dueDate) } : {}),
				archived: false,
				createdAt: now,
				updatedAt: now,
			}
			tickets = [...tickets, created]
			return ok(created)
		},
		edit: async (project, slug, edit) => {
			const found = find(project, slug)
			if (!found) return err(TicketsError.NotFound)
			const title = edit.title?.trim()
			if (title !== undefined && (title === '' || title.length > TITLE_MAX)) return err(TicketsError.Invalid)
			const reaches = (id: string, seen: ReadonlySet<string> = new Set()): boolean =>
				id === found.id ||
				(!seen.has(id) &&
					(tickets.find(item => item.id === id)?.dependsOn ?? []).some(next => reaches(next, new Set([...seen, id]))))
			if (edit.dependsOn?.some(id => reaches(id))) return err(TicketsError.Invalid)
			const { dueDate, archivedAt, archivedBy, ...rest } = found
			const archive =
				edit.archived === false ? {} : { ...(archivedAt ? { archivedAt } : {}), ...(archivedBy ? { archivedBy } : {}) }
			const due = edit.dueDate === undefined ? dueDate : edit.dueDate === '' ? undefined : new Date(edit.dueDate)
			return ok(
				save({
					...rest,
					...(due === undefined ? {} : { dueDate: due }),
					...archive,
					...(edit.assignee !== undefined ? { assignee: edit.assignee.trim() } : {}),
					...(title !== undefined ? { title } : {}),
					...(edit.priority ? { priority: edit.priority } : {}),
					...(edit.note !== undefined ? { note: edit.note } : {}),
					...(edit.archived === true && !found.archived
						? { archived: true, archivedAt: new Date(), archivedBy: 'demo' }
						: {}),
					...(edit.archived === false ? { archived: false } : {}),
					...(edit.dependsOn ? { dependsOn: edit.dependsOn } : {}),
					...(edit.relatedTo ? { relatedTo: edit.relatedTo } : {}),
					updatedAt: new Date(),
				}),
			)
		},
		setStatus: async (project, slug, status) => {
			const found = find(project, slug)
			if (!found) return err(TicketsError.NotFound)
			if (found.status === 'cancelled' && status !== 'cancelled') return err(TicketsError.Conflict)
			return ok(save({ ...found, status, updatedAt: new Date() }))
		},
		resolve: async (project, slug, answer) => {
			const found = find(project, slug)
			if (!found) return err(TicketsError.NotFound)
			const trimmed = answer.trim()
			if (trimmed === '' || trimmed.length > 300) return err(TicketsError.Invalid)
			return ok(save({ ...found, status: 'done', resolution: trimmed, updatedAt: new Date() }))
		},
	}
}

export { createFixtureTickets, DEMO_TICKETS }
