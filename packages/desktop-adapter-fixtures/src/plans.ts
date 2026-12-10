import type { Plan } from '@thom/desktop-core/domain/plan'
import { PlansError, type PlansPort } from '@thom/desktop-core/ports/plans'
import { err, ok } from '@thom/safe-return'
import { hoursBefore } from './clock'
import { freeSlug, slugOf } from './slug'

const plan = (seed: {
	readonly slug: string
	readonly title: string
	readonly goal: string
	readonly status: Plan['status']
	readonly project?: string
	readonly ticket?: string
	readonly tags?: readonly string[]
	readonly hoursAgo: number
}): Plan => ({
	id: seed.slug,
	projectId: seed.project ?? 'folio',
	...(seed.ticket ? { ticketId: seed.ticket } : {}),
	slug: seed.slug,
	title: seed.title,
	goal: seed.goal,
	status: seed.status,
	tags: seed.tags ?? [],
	createdBy: 'demo',
	createdAt: hoursBefore(seed.hoursAgo + 72),
	updatedAt: hoursBefore(seed.hoursAgo),
})

const DEMO_PLANS: readonly Plan[] = [
	plan({
		slug: 'make-the-work-legible',
		title: 'Make the work legible',
		goal: 'One canvas, three modes: scan, focus, read. The tree stays legible at every depth.',
		status: 'active',
		ticket: 'make-the-work-legible',
		tags: ['ui', 'tree'],
		hoursAgo: 4,
	}),
	plan({
		slug: 'search-repository',
		title: 'Search repository',
		goal: 'Rank titles over bodies, then add filters for kind and project.',
		status: 'active',
		hoursAgo: 7,
	}),
	plan({
		slug: 'agent-capture',
		title: 'Agent capture',
		goal: 'Logs, handoffs and resolutions arrive without a human typing them.',
		status: 'draft',
		hoursAgo: 30,
	}),
	plan({
		slug: 'pocketbase-exit',
		title: 'Leave PocketBase behind',
		goal: 'Markdown and git are the only storage.',
		status: 'done',
		tags: ['backend'],
		hoursAgo: 400,
	}),
	plan({
		slug: 'phone-companion',
		title: 'Phone companion',
		goal: 'Read and triage on a phone.',
		status: 'abandoned',
		project: 'scenarios',
		hoursAgo: 300,
	}),
]

const createFixturePlans = (seed: readonly Plan[] = DEMO_PLANS): PlansPort => {
	let plans = seed

	return {
		list: async project => ok(plans.filter(item => item.projectId === project)),
		get: async (project, reference) => {
			const found = plans.find(item => item.projectId === project && (item.slug === reference || item.id === reference))
			return found ? ok(found) : err(PlansError.NotFound)
		},
		update: async (project, reference, draft) => {
			const found = plans.find(item => item.projectId === project && (item.slug === reference || item.id === reference))
			if (found === undefined) return err(PlansError.NotFound)
			const title = draft.title.trim()
			if (title === '') return err(PlansError.Invalid)
			const next = {
				...found,
				title,
				goal: draft.goal.trim(),
				status: draft.status,
				updatedAt: new Date(),
			}
			plans = plans.map(item => (item.id === found.id ? next : item))
			return ok(next)
		},
		create: async (project, draft) => {
			const title = draft.title.trim()
			const base = slugOf(title)
			if (base === '') return err(PlansError.Invalid)
			const slug = freeSlug(base, new Set(plans.filter(item => item.projectId === project).map(item => item.slug)))
			const now = new Date()
			const created: Plan = {
				id: `${project}/${slug}`,
				projectId: project,
				...(draft.ticket ? { ticketId: draft.ticket } : {}),
				slug,
				title,
				goal: draft.goal.trim(),
				status: draft.status,
				tags: [],
				createdBy: 'demo',
				createdAt: now,
				updatedAt: now,
			}
			plans = [...plans, created]
			return ok(created)
		},
	}
}

export { createFixturePlans, DEMO_PLANS }
