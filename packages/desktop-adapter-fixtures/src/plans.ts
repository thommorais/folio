import type { Plan } from '@thom/desktop-core/domain/plan'
import { PlansError, type PlansPort } from '@thom/desktop-core/ports/plans'
import { err, ok } from '@thom/safe-return'
import { hoursBefore } from './clock'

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

const createFixturePlans = (seed: readonly Plan[] = DEMO_PLANS): PlansPort => ({
	list: async project => ok(seed.filter(item => item.projectId === project)),
	get: async (project, reference) => {
		const found = seed.find(item => item.projectId === project && (item.slug === reference || item.id === reference))
		return found ? ok(found) : err(PlansError.NotFound)
	},
})

export { createFixturePlans, DEMO_PLANS }
