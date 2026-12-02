import { describe, expect, it } from 'vitest'
import { anEntry } from '../../test/records'
import type { FeedbackItem } from './feedback'
import type { Interview, Question } from './interview'
import type { VerifyCheck, VerifyRun } from './verify-run'
import {
	isUnread,
	markRead,
	needsYou,
	unreadCount,
	type FeedTicket,
	type NeedsYouItem,
	type NeedsYouSources,
	type ProjectScope,
	type ReviewRequest,
} from './needs-you'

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

const check = (name: string, state: VerifyCheck['state'], pkg = ''): VerifyCheck => ({
	name,
	package: pkg,
	state,
	command: '',
	source: '',
	exitCode: undefined,
	durationMs: 0,
	output: '',
	scope: '',
	reason: '',
})

const run = (id: string, over: Partial<VerifyRun> = {}): VerifyRun => ({
	id,
	repo: 'git@github.com:thom/folio.git',
	path: '',
	goal: `Run ${id}`,
	startedAt: new Date('2026-12-01T10:00:00Z'),
	finishedAt: new Date('2026-12-01T10:05:00Z'),
	checks: [],
	judgments: [],
	finished: true,
	failed: false,
	lost: false,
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
				failed: false,
				at: new Date('2026-12-01T09:00:00Z'),
			},
		])
	})

	it('marks a handoff whose session could not finish', () => {
		const items = needsYou({
			...empty,
			handoffs: [{ project, ticket: ticket('gate'), entry: anEntry('h1', { kind: 'handoff', body: 'x', outcome: 'failed' }) }],
		})

		expect(items[0]?.kind === 'handoff' && items[0].failed).toBe(true)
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

	it('lists a failed run with its failed checks as preview', () => {
		const failed = run('r1', {
			failed: true,
			checks: [check('lint', 'pass'), check('test', 'fail', 'packages/ui'), check('types', 'fail')],
		})

		expect(needsYou(empty, [failed])).toEqual([
			{
				kind: 'run',
				key: 'run:r1',
				run: 'r1',
				where: 'thom/folio',
				title: 'Run r1',
				preview: 'packages/ui:test · types',
				at: new Date('2026-12-01T10:05:00Z'),
			},
		])
	})

	it('drops a failed run when a later run on the same repo and path passed', () => {
		const items = needsYou(empty, [
			run('r1', { failed: true, startedAt: new Date('2026-12-01T10:00:00Z') }),
			run('r2', { startedAt: new Date('2026-12-01T11:00:00Z') }),
			run('r3', { failed: true, path: 'apps/web', startedAt: new Date('2026-12-01T09:00:00Z') }),
		])

		expect(items.map(item => item.key)).toEqual(['run:r3'])
	})

	it('keeps a failed run when the later run is still running or ended early', () => {
		const items = needsYou(empty, [
			run('r1', { failed: true, startedAt: new Date('2026-12-01T10:00:00Z') }),
			run('r2', { finished: false, finishedAt: undefined, startedAt: new Date('2026-12-01T11:00:00Z') }),
			run('r3', { lost: true, startedAt: new Date('2026-12-01T12:00:00Z') }),
		])

		expect(items.map(item => item.key)).toEqual(['run:r1'])
	})

	it('orders runs with the other items newest first', () => {
		const items = needsYou(
			{ ...empty, feedback: [{ project, item: feedback('f1', { createdAt: new Date('2026-12-01T10:02:00Z') }) }] },
			[run('r1', { failed: true })],
		)

		expect(items.map(item => item.key)).toEqual(['run:r1', 'feedback:thread:f1'])
	})
})

const request = (id: string, over: Partial<ReviewRequest> = {}): ReviewRequest => ({
	id,
	repo: 'git@github.com:thom/folio.git',
	dir: '/src/folio',
	goal: `Review goal ${id}`,
	status: 'awaiting_human',
	at: new Date('2026-12-01T10:00:00Z'),
	...over,
})

describe('review requests', () => {
	it('lists a review that waits on the human with the command to decide it', () => {
		expect(needsYou(empty, [], [request('rv_a')])).toEqual([
			{
				kind: 'review',
				key: 'review:rv_a',
				review: 'rv_a',
				where: 'thom/folio',
				title: 'Review goal rv_a',
				preview: 'Both agents signed off',
				command: "cd '/src/folio' && folio-review decide rv_a --outcome accept",
				at: new Date('2026-12-01T10:00:00Z'),
			},
		])
	})

	it('says when the review ran out of budget', () => {
		const [found] = needsYou(empty, [], [request('rv_a', { status: 'needs_human' })])

		expect(found?.preview).toBe('The review ran out of budget with gaps left')
	})

	it('names a review without a goal by its id', () => {
		const [found] = needsYou(empty, [], [request('rv_a', { goal: '' })])

		expect(found?.title).toBe('Review rv_a')
	})

	it('quotes a directory that holds a quote', () => {
		const [found] = needsYou(empty, [], [request('rv_a', { dir: "/src/thom's" })])

		expect(found?.kind === 'review' && found.command).toBe("cd '/src/thom'\\''s' && folio-review decide rv_a --outcome accept")
	})
})

const item =(key: string, at: string): NeedsYouItem => ({
	kind: 'run',
	key,
	run: key,
	where: 'thom/folio',
	title: key,
	preview: '',
	at: new Date(at),
})

describe('read marks', () => {
	const first = item('run:r1', '2026-12-01T10:00:00Z')
	const second = item('run:r2', '2026-12-01T11:00:00Z')

	it('counts an item without a mark as unread', () => {
		expect(isUnread(first, {})).toBe(true)
		expect(unreadCount([first, second], {})).toBe(2)
	})

	it('reads an item once it is marked', () => {
		const marks = markRead({}, first, [first, second])

		expect(marks).toEqual({ 'run:r1': '2026-12-01T10:00:00.000Z' })
		expect(isUnread(first, marks)).toBe(false)
		expect(unreadCount([first, second], marks)).toBe(1)
	})

	it('counts an item as unread again when it has newer activity', () => {
		const marks = markRead({}, first, [first])

		expect(isUnread({ ...first, at: new Date('2026-12-01T12:00:00Z') }, marks)).toBe(true)
	})

	it('forgets the marks of items that left the feed', () => {
		const marks = markRead({ 'run:gone': '2026-11-01T10:00:00.000Z', 'run:r2': '2026-12-01T11:00:00.000Z' }, first, [
			first,
			second,
		])

		expect(marks).toEqual({ 'run:r1': '2026-12-01T10:00:00.000Z', 'run:r2': '2026-12-01T11:00:00.000Z' })
	})
})
