import type { FeedbackItem } from '@thom/folio-domain/core/domain/feedback'
import type { FeedbackPort } from '@thom/folio-domain/core/ports/feedback'
import { err, ok } from '@thom/folio-domain/lib/result'
import { afterEach, describe, expect, it, vi } from 'vitest'

const lists: Record<string, ReturnType<typeof vi.fn>> = {
	journ_projects: vi.fn(),
	journ_interviews: vi.fn(),
	journ_entries: vi.fn(),
}

vi.mock('./client', () => ({
	getPocketBaseClient: () => ({ collection: (name: string) => ({ getFullList: lists[name] }) }),
}))

const { createNeedsYouAdapter } = await import('./needs-you-adapter')

const project = {
	id: 'p1',
	slug: 'folio',
	name: 'Folio',
	expand: { domain: { slug: 'web', expand: { client: { slug: 'acme' } } } },
}

const issue = { id: 'i1', slug: 'gate', title: 'Gate', status: 'in_progress', archived: false }

const thread: FeedbackItem = {
	kind: 'thread',
	id: 'f1',
	host: 'app.acme.test',
	page: '/settings',
	status: 'open',
	issueId: undefined,
	author: undefined,
	createdAt: new Date('2026-12-01T09:00:00Z'),
	summary: 'The button is cut',
	messages: [],
	corrections: [],
}

const feedbackPort = (list: FeedbackPort['list']): FeedbackPort =>
	({ list, dismiss: vi.fn(), createTicket: vi.fn() }) as FeedbackPort

const scope = { client: 'acme', domain: 'web', slug: 'folio', name: 'Folio' }

describe('needs-you adapter', () => {
	afterEach(() => {
		vi.resetAllMocks()
	})

	it('joins each record to its project and ticket, and loads feedback per project', async () => {
		lists.journ_projects?.mockResolvedValue([project])
		lists.journ_interviews?.mockResolvedValue([
			{
				id: 'iv1',
				issue: 'i1',
				project: 'p1',
				topic: 'Gate',
				state: { questions: [] },
				agent_status: 'waiting',
				agent_since: '2026-12-01T10:00:00Z',
				handled: 0,
				finished_at: '',
				created: '2026-12-01T09:00:00Z',
				expand: { issue },
			},
		])
		lists.journ_entries?.mockResolvedValue([
			{
				id: 'h1',
				kind: 'handoff',
				project: 'p1',
				issue: 'i1',
				body: 'State: x',
				created: '2026-12-01T11:00:00Z',
				updated: '2026-12-01T11:00:00Z',
				expand: { issue },
			},
		])
		const list = vi.fn(async () => ok([thread] as readonly FeedbackItem[]))

		const result = await createNeedsYouAdapter(feedbackPort(list)).list()

		expect(list).toHaveBeenCalledWith('acme/web/folio')
		expect(result.success).toBe(true)
		if (!result.success) return
		expect(result.value.interviews.map(i => [i.project, i.ticket.slug, i.interview.id])).toEqual([[scope, 'gate', 'iv1']])
		expect(result.value.handoffs.map(h => [h.project, h.ticket.status, h.entry.id])).toEqual([
			[scope, 'in_progress', 'h1'],
		])
		expect(result.value.feedback).toEqual([{ project: scope, item: thread }])
	})

	it('drops a record whose project is not in the project list', async () => {
		lists.journ_projects?.mockResolvedValue([project])
		lists.journ_interviews?.mockResolvedValue([])
		lists.journ_entries?.mockResolvedValue([
			{ id: 'h1', kind: 'handoff', project: 'gone', issue: 'i1', body: '', created: '', updated: '', expand: { issue } },
		])

		const result = await createNeedsYouAdapter(feedbackPort(vi.fn(async () => ok([])))).list()

		expect(result.success && result.value.handoffs).toEqual([])
	})

	it('names the source that failed', async () => {
		lists.journ_projects?.mockResolvedValue([project])
		lists.journ_interviews?.mockRejectedValue(new Error('Network down.'))
		lists.journ_entries?.mockResolvedValue([])

		const result = await createNeedsYouAdapter(feedbackPort(vi.fn(async () => ok([])))).list()

		expect(result).toMatchObject({ success: false, error: { message: 'Failed to load the interviews: Network down.' } })
	})

	it('names the project whose feedback failed', async () => {
		lists.journ_projects?.mockResolvedValue([project])
		lists.journ_interviews?.mockResolvedValue([])
		lists.journ_entries?.mockResolvedValue([])

		const result = await createNeedsYouAdapter(feedbackPort(vi.fn(async () => err(new Error('Forbidden.'))))).list()

		expect(result).toMatchObject({ success: false, error: { message: 'Failed to load the feedback of Folio: Forbidden.' } })
	})
})
