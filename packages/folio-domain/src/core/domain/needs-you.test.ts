import { describe, expect, it } from 'vitest'
import { anEntry } from '../../test/records'
import type { FeedbackItem } from './feedback'
import type { Interview, Question } from './interview'
import { needsYou, type FeedTicket, type NeedsYouSources, type ProjectScope } from './needs-you'

const project: ProjectScope = { client: 'acme', domain: 'web', slug: 'folio', name: 'Folio' }

const ticket = (slug: string, over: Partial<FeedTicket> = {}): FeedTicket => ({
	id: `id-${slug}`,
	slug,
	title: `Ticket ${slug}`,
	status: 'open',
	archived: false,
	...over,
})

const question = (id: string, status: Question['status']): Question => ({
	id,
	round: 1,
	deps: [],
	title: `Question ${id}`,
	body: '',
	options: [],
	rec: { why: '' },
	status,
	durable: false,
	updated: false,
	thread: [],
})

const interview = (questions: readonly Question[], over: Partial<Interview> = {}): Interview => ({
	id: 'iv1' as Interview['id'],
	issueId: 'id-gate',
	topic: 'Gate',
	note: '',
	terms: [],
	questions,
	agentStatus: 'waiting',
	agentSince: new Date('2026-12-01T10:00:00Z'),
	handled: 0,
	...over,
})

const feedback = (id: string, over: Partial<FeedbackItem> = {}): FeedbackItem => ({
	kind: 'thread',
	id,
	host: 'app.acme.test',
	page: '/settings',
	status: 'open',
	issueId: undefined,
	author: undefined,
	createdAt: new Date('2026-12-01T09:00:00Z'),
	summary: `Feedback ${id}`,
	messages: [],
	corrections: [],
	...over,
})

const empty: NeedsYouSources = { interviews: [], handoffs: [], feedback: [] }

describe('needsYou', () => {
	it('lists an interview with open questions, with the first open question as preview', () => {
		const items = needsYou({
			...empty,
			interviews: [
				{
					project,
					ticket: ticket('gate'),
					interview: interview([question('q1', 'answered'), question('q2', 'open'), question('q3', 'reopened')]),
				},
			],
		})

		expect(items).toEqual([
			{
				kind: 'interview',
				key: 'interview:iv1',
				project,
				ticket: 'gate',
				title: 'Ticket gate',
				preview: 'Question q2',
				count: 2,
				at: new Date('2026-12-01T10:00:00Z'),
			},
		])
	})

	it('leaves out a finished interview and one with no open question', () => {
		const items = needsYou({
			...empty,
			interviews: [
				{ project, ticket: ticket('a'), interview: interview([question('q1', 'answered')]) },
				{
					project,
					ticket: ticket('b'),
					interview: interview([question('q1', 'open')], { finishedAt: new Date('2026-12-01T11:00:00Z') }),
				},
			],
		})

		expect(items).toEqual([])
	})

	it('keeps only the newest handoff of a ticket, with the first line of its body as preview', () => {
		const older = anEntry('h1', {
			kind: 'handoff',
			body: 'State: old',
			createdAt: new Date('2026-12-01T08:00:00Z'),
		})
		const newer = anEntry('h2', {
			kind: 'handoff',
			body: 'State: gate missing.\nNext: wire it.',
			createdAt: new Date('2026-12-01T09:00:00Z'),
		})

		const items = needsYou({
			...empty,
			handoffs: [
				{ project, ticket: ticket('gate'), entry: older },
				{ project, ticket: ticket('gate'), entry: newer },
			],
		})

		expect(items).toEqual([
			{
				kind: 'handoff',
				key: 'handoff:h2',
				project,
				ticket: 'gate',
				title: 'Ticket gate',
				preview: 'State: gate missing.',
				at: new Date('2026-12-01T09:00:00Z'),
			},
		])
	})

	it('leaves out handoffs of closed or archived tickets', () => {
		const handoff = anEntry('h1', { kind: 'handoff', body: 'State: x' })

		const items = needsYou({
			...empty,
			handoffs: [
				{ project, ticket: ticket('done', { status: 'done' }), entry: handoff },
				{ project, ticket: ticket('cancelled', { status: 'cancelled' }), entry: handoff },
				{ project, ticket: ticket('shelved', { archived: true }), entry: handoff },
			],
		})

		expect(items).toEqual([])
	})

	it('lists open feedback with its page, dated by the newest message', () => {
		const items = needsYou({
			...empty,
			feedback: [
				{
					project,
					item: feedback('f1', {
						messages: [
							{ id: 'm1', author: undefined, content: 'a', at: new Date('2026-12-01T09:30:00Z') },
							{ id: 'm2', author: undefined, content: 'b', at: new Date('2026-12-01T09:45:00Z') },
						],
					}),
				},
				{ project, item: feedback('f2', { status: 'resolved' }) },
				{ project, item: feedback('f3', { status: 'dismissed' }) },
			],
		})

		expect(items).toEqual([
			{
				kind: 'feedback',
				key: 'feedback:thread:f1',
				project,
				title: 'Feedback f1',
				preview: 'app.acme.test/settings',
				url: 'https://app.acme.test/settings',
				at: new Date('2026-12-01T09:45:00Z'),
			},
		])
	})

	it('orders every item newest first', () => {
		const items = needsYou({
			interviews: [
				{
					project,
					ticket: ticket('gate'),
					interview: interview([question('q1', 'open')], { agentSince: new Date('2026-12-01T10:00:00Z') }),
				},
			],
			handoffs: [
				{
					project,
					ticket: ticket('nav'),
					entry: anEntry('h1', { kind: 'handoff', body: 'x', createdAt: new Date('2026-12-01T12:00:00Z') }),
				},
			],
			feedback: [{ project, item: feedback('f1', { createdAt: new Date('2026-12-01T11:00:00Z') }) }],
		})

		expect(items.map(item => item.key)).toEqual(['handoff:h1', 'feedback:thread:f1', 'interview:iv1'])
	})
})
