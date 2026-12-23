import type { Feedback } from '@thom/desktop-core/domain/feedback'
import { FeedbackError, type FeedbackPort } from '@thom/desktop-core/ports/feedback'
import { err, ok } from '@thom/safe-return'
import { hoursBefore } from './clock'

const item = (seed: {
	readonly id: string
	readonly page: string
	readonly host?: string
	readonly content: string
	readonly author: string
	readonly status: Feedback['status']
	readonly kind?: Feedback['kind']
	readonly hoursAgo: number
	readonly messages?: Feedback['messages']
}): Feedback => ({
	id: seed.id,
	projectId: 'folio',
	kind: seed.kind ?? 'thread',
	page: seed.page,
	host: seed.host ?? 'folio.local',
	author: seed.author,
	content: seed.content,
	status: seed.status,
	messages: seed.messages ?? [],
	corrections: [],
	createdAt: hoursBefore(seed.hoursAgo + 24),
	updatedAt: hoursBefore(seed.hoursAgo),
})

const DEMO_FEEDBACK: readonly Feedback[] = [
	item({
		id: 'fb-tree',
		page: '/projects/folio/tickets',
		content: 'The expansion state resets when I come back from a ticket. Keep it open.',
		author: 'demo',
		status: 'open',
		hoursAgo: 9,
		messages: [
			{
				id: 'fb-tree-1',
				author: 'demo',
				content: 'Reproduced with two levels expanded, then cmd+[ back to the list.',
				createdAt: hoursBefore(8),
			},
		],
	}),
	item({
		id: 'fb-empty',
		page: '/projects/folio/activity',
		content: 'The activity empty state says "No activity yet" but the seed has logs.',
		author: 'demo',
		status: 'resolved',
		hoursAgo: 50,
	}),
]

const createFixtureFeedback = (seed: readonly Feedback[] = DEMO_FEEDBACK): FeedbackPort => {
	let items = seed
	const find = (id: string) => items.find(entry => entry.id === id)
	const save = (next: Feedback): Feedback => {
		items = items.map(entry => (entry.id === next.id ? next : entry))
		return next
	}

	return {
		list: async (_project, { status }) => ok(items.filter(entry => status === undefined || entry.status === status)),
		get: async (_project, id) => {
			const found = find(id)
			return found ? ok(found) : err(FeedbackError.NotFound)
		},
		resolve: async (_project, id) => {
			const found = find(id)
			return found ? ok(save({ ...found, status: 'resolved', updatedAt: new Date() })) : err(FeedbackError.NotFound)
		},
		reopen: async (_project, id) => {
			const found = find(id)
			return found ? ok(save({ ...found, status: 'open', updatedAt: new Date() })) : err(FeedbackError.NotFound)
		},
		linkIssue: async (_project, id, ticket) => {
			const found = find(id)
			if (found === undefined) return err(FeedbackError.NotFound)
			const next = {
				...found,
				...(ticket === undefined ? {} : { ticketId: ticket }),
				updatedAt: new Date(),
			}
			return ok(save(next))
		},
		dismiss: async (_project, id) => {
			const found = find(id)
			return found ? ok(save({ ...found, status: 'dismissed', updatedAt: new Date() })) : err(FeedbackError.NotFound)
		},
	}
}

export { createFixtureFeedback, DEMO_FEEDBACK }
