import { afterEach, describe, expect, it, vi } from 'vitest'
import { userId } from '@thom/folio-domain/core/domain/project'

const send = vi.fn()

vi.mock('./client', () => ({
	getPocketBaseClient: () => ({ send }),
}))

const { createDecisionsAdapter } = await import('./decisions-adapter')

const wire = {
	id: 'd1',
	project_id: 'p1',
	number: 7,
	ref: 'ADR-0007',
	slug: 'tree-or-graph',
	status: 'superseded',
	version: 3,
	content: {
		title: 'Tree or graph',
		context: 'Blockers cross branches.',
		drivers: [],
		options: [
			{ k: 'a', text: 'Tree', pros: ['simple'], cons: [] },
			{ k: 'b', text: 'Graph', pros: [], cons: ['cycles'] },
		],
		chosen: 'b',
		outcome: 'Graph',
		why: 'Edges show blockers.',
		positive: [],
		negative: [],
		links: [],
	},
	issue_id: 'i1',
	interview_id: 'iv1',
	question_id: 'q1',
	superseded_by: 'd2',
	decided_at: '2026-11-21T09:00:00Z',
	created_by: 'u1',
	created_at: '2026-11-20T10:00:00Z',
	updated_at: '2026-11-22T10:00:00Z',
}

describe('decisions adapter', () => {
	afterEach(() => {
		vi.resetAllMocks()
	})

	it('lists the decisions of a project, filtered by status', async () => {
		send.mockResolvedValueOnce({ decisions: [wire] })

		const result = await createDecisionsAdapter().list('acme/web/p1', { status: 'accepted' })

		expect(send).toHaveBeenCalledWith('/api/folio/projects/acme%2Fweb%2Fp1/decisions?status=accepted&limit=500', {
			method: 'GET',
		})
		expect(result).toEqual({
			success: true,
			value: [
				{
					id: 'd1',
					number: 7,
					ref: 'ADR-0007',
					slug: 'tree-or-graph',
					status: 'superseded',
					version: 3,
					content: {
						title: 'Tree or graph',
						context: 'Blockers cross branches.',
						drivers: [],
						options: [
							{ key: 'a', text: 'Tree', pros: ['simple'], cons: [] },
							{ key: 'b', text: 'Graph', pros: [], cons: ['cycles'] },
						],
						chosen: 'b',
						outcome: 'Graph',
						why: 'Edges show blockers.',
						positive: [],
						negative: [],
						links: [],
					},
					issueId: 'i1',
					interviewId: 'iv1',
					questionId: 'q1',
					supersedes: undefined,
					supersededBy: 'd2',
					decidedAt: new Date('2026-11-21T09:00:00Z'),
					createdBy: userId('u1'),
					createdAt: new Date('2026-11-20T10:00:00Z'),
					updatedAt: new Date('2026-11-22T10:00:00Z'),
				},
			],
		})
	})

	it('reads lists that the server left null as empty', async () => {
		send.mockResolvedValueOnce({
			...wire,
			content: {
				...wire.content,
				drivers: null,
				options: [{ k: 'a', text: 'Tree', pros: null, cons: null }],
				chosen: undefined,
			},
		})

		const result = await createDecisionsAdapter().get('p1', 7)

		expect(send).toHaveBeenCalledWith('/api/folio/projects/p1/decisions/7', { method: 'GET' })
		expect(result.success && result.value.content.drivers).toEqual([])
		expect(result.success && result.value.content.options[0]).toEqual({ key: 'a', text: 'Tree', pros: [], cons: [] })
		expect(result.success && result.value.content.chosen).toBeUndefined()
	})

	it('lists the versions oldest first', async () => {
		send.mockResolvedValueOnce({
			versions: [{ version: 1, status: 'proposed', content: wire.content, author: 'u1', at: '2026-11-20T10:00:00Z' }],
		})

		const result = await createDecisionsAdapter().versions('p1', 7)

		expect(send).toHaveBeenCalledWith('/api/folio/projects/p1/decisions/7/versions', { method: 'GET' })
		expect(result.success && result.value[0]).toMatchObject({
			version: 1,
			status: 'proposed',
			author: userId('u1'),
			at: new Date('2026-11-20T10:00:00Z'),
		})
	})

	it('sets the status', async () => {
		send.mockResolvedValueOnce({ ...wire, status: 'accepted', superseded_by: undefined })

		const result = await createDecisionsAdapter().setStatus('p1', 7, 'accepted')

		expect(send).toHaveBeenCalledWith('/api/folio/projects/p1/decisions/7/status', {
			method: 'POST',
			body: { status: 'accepted' },
		})
		expect(result.success && result.value.status).toBe('accepted')
	})

	it('sends a revision in the wire shape of the server', async () => {
		send.mockResolvedValueOnce({ ...wire, status: 'proposed', version: 4 })

		const result = await createDecisionsAdapter().revise('p1', 7, {
			title: 'Tree or graph',
			context: '',
			drivers: ['show blockers'],
			options: [{ key: 'a', text: 'Tree', pros: ['simple'], cons: [] }, { key: 'b', text: 'Graph', pros: [], cons: [] }],
			chosen: undefined,
			outcome: 'A tree with links.',
			why: '',
			positive: [],
			negative: [],
			links: [],
		})

		expect(send).toHaveBeenCalledWith('/api/folio/projects/p1/decisions/7', {
			method: 'PATCH',
			body: {
				content: {
					title: 'Tree or graph',
					context: '',
					drivers: ['show blockers'],
					options: [{ k: 'a', text: 'Tree', pros: ['simple'], cons: [] }, { k: 'b', text: 'Graph', pros: [], cons: [] }],
					outcome: 'A tree with links.',
					why: '',
					positive: [],
					negative: [],
					links: [],
				},
			},
		})
		expect(result.success && result.value.version).toBe(4)
	})

	it('shows the server message when a revision is refused', async () => {
		send.mockRejectedValueOnce(Object.assign(new Error('bad'), { response: { message: 'the decision is accepted and cannot change' } }))

		const result = await createDecisionsAdapter().revise('p1', 7, {
			title: 'x', context: '', drivers: [], options: [], chosen: undefined, outcome: 'x', why: '', positive: [], negative: [], links: [],
		})

		expect(!result.success && result.error.message).toBe('Could not save the revision: the decision is accepted and cannot change')
	})

	it('shows the message the server sent when a call fails', async () => {
		send.mockRejectedValueOnce(
			Object.assign(new Error('bad'), { response: { message: 'only the creator of a decision changes its status' } }),
		)

		const result = await createDecisionsAdapter().setStatus('p1', 7, 'accepted')

		expect(result.success).toBe(false)
		expect(!result.success && result.error.message).toBe(
			'Could not change the status: only the creator of a decision changes its status',
		)
	})

	it('refuses an answer it cannot read', async () => {
		send.mockResolvedValueOnce({ decisions: [{ id: 'd1' }] })

		const result = await createDecisionsAdapter().list('p1')

		expect(!result.success && result.error.message).toBe('The server sent an unexpected answer.')
	})
})
