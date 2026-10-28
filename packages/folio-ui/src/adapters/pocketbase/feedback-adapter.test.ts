import { afterEach, describe, expect, it, vi } from 'vitest'
import { FEEDBACK_KIND } from '@thom/folio-domain/core/domain/feedback'
import { issueId } from '@thom/folio-domain/core/domain/issue'
import { userId } from '@thom/folio-domain/core/domain/project'

const send = vi.fn()

vi.mock('./client', () => ({
	getPocketBaseClient: () => ({ send }),
}))

const { createFeedbackAdapter } = await import('./feedback-adapter')

const thread = {
	id: 't1',
	host: 'example.com',
	anchor: { xpath: '/html/body/h1', offsetRatio: { x: 0, y: 0 }, page: '/pricing' },
	messages: [
		{ id: 'm1', author: 'u1', content: 'The link is broken.', timestamp: 1000, updatedAt: 0 },
		{ id: 'm2', author: 'u2', content: 'Same here.', timestamp: 2000, updatedAt: 0 },
	],
	resolved: false,
	status: 'open',
	author: 'u1',
	createdAt: 1000,
}

const doc = {
	id: 'd1',
	host: 'example.com',
	anchor: { xpath: '/html/body/p', offsetRatio: { x: 0, y: 0 }, page: '/' },
	content: 'Shorten the intro.',
	corrections: [{ id: 'c1', author: 'u2', content: 'Cut the first clause.', timestamp: 3000, status: 'pending' }],
	status: 'dismissed',
	issueId: 'i9',
	author: '',
	createdAt: 2500,
}

describe('feedback adapter', () => {
	afterEach(() => {
		vi.resetAllMocks()
	})

	it('lists the threads and docs of a project as feedback items', async () => {
		send.mockResolvedValueOnce({ threads: [thread], docs: [doc] })

		const result = await createFeedbackAdapter().list('acme/web/p1')

		expect(send).toHaveBeenCalledWith('/api/folio/projects/acme%2Fweb%2Fp1/feedback', { method: 'GET' })
		expect(result).toEqual({
			success: true,
			value: [
				{
					kind: FEEDBACK_KIND.THREAD,
					id: 't1',
					host: 'example.com',
					page: '/pricing',
					status: 'open',
					issueId: undefined,
					author: userId('u1'),
					createdAt: new Date(1000),
					summary: 'The link is broken.',
					messages: [
						{ id: 'm1', author: userId('u1'), content: 'The link is broken.', at: new Date(1000) },
						{ id: 'm2', author: userId('u2'), content: 'Same here.', at: new Date(2000) },
					],
					corrections: [],
				},
				{
					kind: FEEDBACK_KIND.DOC,
					id: 'd1',
					host: 'example.com',
					page: '/',
					status: 'dismissed',
					issueId: issueId('i9'),
					author: undefined,
					createdAt: new Date(2500),
					summary: 'Shorten the intro.',
					messages: [],
					corrections: [
						{ id: 'c1', author: userId('u2'), content: 'Cut the first clause.', at: new Date(3000), status: 'pending' },
					],
				},
			],
		})
	})

	it('asks for dismissed items only when told to', async () => {
		send.mockResolvedValue({})

		await createFeedbackAdapter().list('p1', { dismissed: true })
		await createFeedbackAdapter().list('p1', { dismissed: false })

		expect(send).toHaveBeenNthCalledWith(1, '/api/folio/projects/p1/feedback?dismissed=1', { method: 'GET' })
		expect(send).toHaveBeenNthCalledWith(2, '/api/folio/projects/p1/feedback', { method: 'GET' })
	})

	it('treats a missing list as empty', async () => {
		send.mockResolvedValueOnce({})

		const result = await createFeedbackAdapter().list('p1')

		expect(result).toEqual({ success: true, value: [] })
	})

	it('rejects an answer it cannot read', async () => {
		send.mockResolvedValueOnce({ threads: [{ ...thread, status: 'archived' }] })

		const result = await createFeedbackAdapter().list('p1')

		expect(result).toMatchObject({ success: false, error: { message: 'The server sent an unexpected answer.' } })
	})

	it.each([
		[FEEDBACK_KIND.THREAD, '/api/folio/feedback/threads/t%201/dismiss'],
		[FEEDBACK_KIND.DOC, '/api/folio/feedback/docs/t%201/dismiss'],
	])('dismisses a %s at its own path', async (kind, path) => {
		send.mockResolvedValueOnce({})

		const result = await createFeedbackAdapter().dismiss(kind, 't 1')

		expect(send).toHaveBeenCalledWith(path, { method: 'POST' })
		expect(result).toEqual({ success: true, value: undefined })
	})

	it('creates a ticket and returns its id and slug', async () => {
		send.mockResolvedValueOnce({ id: 'i1', slug: 'fix-link', title: 'The link is broken.' })

		const result = await createFeedbackAdapter().createTicket(FEEDBACK_KIND.DOC, 'd1')

		expect(send).toHaveBeenCalledWith('/api/folio/feedback/docs/d1/ticket', { method: 'POST' })
		expect(result).toEqual({ success: true, value: { id: 'i1', slug: 'fix-link' } })
	})

	it('rejects a ticket answer without a slug', async () => {
		send.mockResolvedValueOnce({ id: 'i1' })

		const result = await createFeedbackAdapter().createTicket(FEEDBACK_KIND.THREAD, 't1')

		expect(result).toMatchObject({ success: false, error: { message: 'The server sent an unexpected answer.' } })
	})

	it.each([
		['list', () => createFeedbackAdapter().list('p1'), 'Failed to load the feedback: '],
		['dismiss', () => createFeedbackAdapter().dismiss(FEEDBACK_KIND.THREAD, 't1'), 'Could not dismiss: '],
		['createTicket', () => createFeedbackAdapter().createTicket(FEEDBACK_KIND.THREAD, 't1'), 'Could not create the ticket: '],
	])('reports a failed %s with the message the server sent', async (_, call, prefix) => {
		send.mockRejectedValueOnce(Object.assign(new Error('Request failed.'), { response: { message: 'This item already has a ticket.' } }))

		const result = await call()

		expect(result).toMatchObject({ success: false, error: { message: `${prefix}This item already has a ticket.` } })
	})

	it('falls back to the error text when the server sent no message', async () => {
		send.mockRejectedValueOnce(new Error('Network down.'))

		const result = await createFeedbackAdapter().dismiss(FEEDBACK_KIND.DOC, 'd1')

		expect(result).toMatchObject({ success: false, error: { message: 'Could not dismiss: Network down.' } })
	})
})
