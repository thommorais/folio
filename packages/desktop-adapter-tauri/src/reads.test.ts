import { DecisionsError } from '@thom/desktop-core/ports/decisions'
import { EntriesError } from '@thom/desktop-core/ports/entries'
import { InterviewsError } from '@thom/desktop-core/ports/interviews'
import { KnowledgeError } from '@thom/desktop-core/ports/knowledge'
import { PlansError } from '@thom/desktop-core/ports/plans'
import { describe, expect, it, vi } from 'vitest'
import { createTauriDecisions } from './decisions'
import { createTauriEntries } from './entries'
import { createTauriEvents } from './events'
import { createTauriFeedback } from './feedback'
import type {
	DecisionDto,
	EntryDto,
	FeedbackDto,
	InterviewDto,
	KnowledgeDto,
	PlanDto,
	SearchHitDto,
	TicketEventDto,
} from './dto'
import type { Invoke } from './invoke'
import { createTauriInterviews } from './interviews'
import { createTauriKnowledge } from './knowledge'
import { createTauriPlans } from './plans'
import { createTauriSearch } from './search'

const planDto = (overrides: Partial<PlanDto> = {}): PlanDto => ({
	id: 'plan-1',
	project_id: 'p1',
	ticket_id: null,
	slug: 'ship-the-tree',
	title: 'Ship the tree',
	goal: 'Read the tree',
	status: 'active',
	tags: ['ui'],
	created_by: '',
	created_at: '2026-12-01T10:00:00Z',
	updated_at: '2026-12-02T10:00:00Z',
	...overrides,
})

const decisionDto = (overrides: Partial<DecisionDto> = {}): DecisionDto => ({
	id: 'adr-1',
	project_id: 'p1',
	number: 1,
	reference: 'ADR-0001',
	slug: 'markdown-as-storage',
	title: 'Markdown is the only storage',
	context: 'Context',
	drivers: ['Offline'],
	options: [{ key: 'markdown', text: 'Markdown', pros: [], cons: [] }],
	chosen: 'markdown',
	outcome: '',
	why: 'Readable',
	positive: [],
	negative: [],
	links: [],
	status: 'accepted',
	version: 2,
	ticket_id: null,
	interview_id: null,
	question_id: '',
	supersedes: null,
	superseded_by: null,
	decided_at: '2026-12-02T10:00:00Z',
	created_by: '',
	created_at: '2026-12-01T10:00:00Z',
	updated_at: '2026-12-02T10:00:00Z',
	...overrides,
})

const knowledgeDto = (overrides: Partial<KnowledgeDto> = {}): KnowledgeDto => ({
	id: 'k1',
	slug: 'lock-contention',
	title: 'Lock contention',
	body: 'Body',
	symptom: 'It blocks',
	errors: ['lock held'],
	cause: 'Two writers',
	fix: 'One lock',
	verification: 'Run twice',
	source: 'ticket',
	created_by: '',
	tags: ['bug'],
	created_at: '2026-12-01T10:00:00Z',
	updated_at: '2026-12-02T10:00:00Z',
	...overrides,
})

const feedbackDto = (overrides: Partial<FeedbackDto> = {}): FeedbackDto => ({
	id: 'fb1',
	project_id: 'p1',
	ticket_id: null,
	kind: 'thread',
	page: '/tickets',
	host: 'folio.local',
	author: 'demo',
	content: 'Keep the tree open',
	status: 'open',
	messages: [{ id: 'm1', author: 'demo', content: 'Reproduced', created_at: '2026-12-02T10:00:00Z' }],
	corrections: [],
	created_at: '2026-12-01T10:00:00Z',
	updated_at: '2026-12-02T10:00:00Z',
	...overrides,
})

const eventDto = (overrides: Partial<TicketEventDto> = {}): TicketEventDto => ({
	id: 'e1',
	project_id: 'p1',
	ticket_id: 't1',
	kind: 'status',
	from: 'open',
	to: 'in_progress',
	actor: 'local',
	source: 'cli',
	agent: '',
	at: '2026-12-02T10:00:00Z',
	meta: {},
	...overrides,
})

const hitDto = (overrides: Partial<SearchHitDto> = {}): SearchHitDto => ({
	kind: 'doc',
	id: 'd1',
	project_slug: 'folio',
	slug: 'architecture',
	title: 'Architecture',
	snippet: 'The socket lives here',
	archived: false,
	...overrides,
})

const fakeInvoke = (responses: Record<string, unknown>): Invoke =>
	vi.fn(async (command: string) => {
		const response = responses[command]
		if (response instanceof Error) throw response.message
		return response
	}) as unknown as Invoke

describe('createTauriPlans', () => {
	it('lists plans and maps their fields', async () => {
		const invoke = fakeInvoke({ list_plans: [planDto()] })

		const result = await createTauriPlans(invoke).list('folio')

		expect(invoke).toHaveBeenCalledWith('list_plans', { project: 'folio' })
		expect(result).toMatchObject({
			success: true,
			data: [{ id: 'plan-1', projectId: 'p1', status: 'active', updatedAt: new Date('2026-12-02T10:00:00Z') }],
		})
	})

	it('creates a plan through the command', async () => {
		const invoke = fakeInvoke({ create_plan: planDto({ title: 'Ship the app', status: 'active' }) })

		const result = await createTauriPlans(invoke).create('folio', {
			title: 'Ship the app',
			goal: 'Everything reads',
			status: 'active',
		})

		expect(invoke).toHaveBeenCalledWith('create_plan', {
			project: 'folio',
			draft: { title: 'Ship the app', goal: 'Everything reads', status: 'active' },
		})
		expect(result.success && result.data.title).toBe('Ship the app')
	})

	it('updates through update_plan', async () => {
		const invoke = fakeInvoke({ update_plan: planDto() })
		const plans = createTauriPlans(invoke)

		await plans.update('folio', 'work', { title: 'Work', goal: '', status: 'active' })

		expect(invoke).toHaveBeenCalledWith('update_plan', {
			project: 'folio',
			plan: 'work',
			draft: { title: 'Work', goal: '', status: 'active' },
		})
	})

	it('reports a missing plan', async () => {
		const result = await createTauriPlans(fakeInvoke({ show_plan: new Error('not found: plan') })).get('folio', 'gone')

		expect(result).toEqual({ success: false, error: PlansError.NotFound })
	})
})

describe('createTauriDecisions', () => {
	it('lists decisions with the status filter', async () => {
		const invoke = fakeInvoke({ list_decisions: [decisionDto()] })

		const result = await createTauriDecisions(invoke).list('folio', { status: 'accepted' })

		expect(invoke).toHaveBeenCalledWith('list_decisions', { project: 'folio', status: 'accepted' })
		expect(result.success && result.data[0]?.options[0]?.key).toBe('markdown')
		expect(result.success && result.data[0]?.decidedAt).toEqual(new Date('2026-12-02T10:00:00Z'))
	})

	it('accepts a decision and reports a refused transition', async () => {
		const invoke = fakeInvoke({ set_decision_status: decisionDto({ status: 'accepted' }) })

		const accepted = await createTauriDecisions(invoke).setStatus('folio', 1, 'accept')
		expect(invoke).toHaveBeenCalledWith('set_decision_status', { project: 'folio', number: 1, action: 'accept' })
		expect(accepted.success && accepted.data.status).toBe('accepted')

		const refused = await createTauriDecisions(
			fakeInvoke({ set_decision_status: new Error('conflict: only a proposed decision can be accepted') }),
		).setStatus('folio', 1, 'accept')
		expect(refused).toEqual({ success: false, error: DecisionsError.Conflict })
	})

	it('lists the archived versions of a decision', async () => {
		const invoke = fakeInvoke({ decision_versions: [decisionDto({ version: 1, status: 'proposed' })] })

		const result = await createTauriDecisions(invoke).versions('folio', 1)

		expect(invoke).toHaveBeenCalledWith('decision_versions', { project: 'folio', number: 1 })
		expect(result.success && result.data[0]?.version).toBe(1)
	})

	it('opens a decision by number', async () => {
		const invoke = fakeInvoke({ show_decision: decisionDto() })

		const result = await createTauriDecisions(invoke).get('folio', 1)

		expect(invoke).toHaveBeenCalledWith('show_decision', { project: 'folio', number: 1 })
		expect(result.success && result.data.reference).toBe('ADR-0001')
	})
})

describe('createTauriKnowledge', () => {
	it('keeps the structured bug fields', async () => {
		const result = await createTauriKnowledge(fakeInvoke({ list_knowledge: [knowledgeDto()] })).list()

		expect(result).toMatchObject({
			success: true,
			data: [{ symptom: 'It blocks', errors: ['lock held'], cause: 'Two writers', fix: 'One lock' }],
		})
	})

	it('creates a note through the command', async () => {
		const invoke = fakeInvoke({ create_knowledge: knowledgeDto({ title: 'Lock contention' }) })

		const result = await createTauriKnowledge(invoke).create({ title: 'Lock contention', body: 'Body', tags: ['bug'] })

		expect(invoke).toHaveBeenCalledWith('create_knowledge', {
			draft: { title: 'Lock contention', body: 'Body', tags: ['bug'] },
		})
		expect(result.success && result.data.title).toBe('Lock contention')
	})

	it('reports a missing note', async () => {
		const result = await createTauriKnowledge(fakeInvoke({ show_knowledge: new Error('not found: knowledge') })).get(
			'missing',
		)

		expect(result).toEqual({ success: false, error: KnowledgeError.NotFound })
	})
})

describe('createTauriSearch', () => {
	it('sends the query with null filters when unscoped', async () => {
		const invoke = fakeInvoke({ search: [hitDto()] })

		const result = await createTauriSearch(invoke).query('socket', {})

		expect(invoke).toHaveBeenCalledWith('search', { text: 'socket', project: null, kind: null })
		expect(result).toEqual({
			success: true,
			data: [
				{
					kind: 'doc',
					id: 'd1',
					projectSlug: 'folio',
					slug: 'architecture',
					title: 'Architecture',
					snippet: 'The socket lives here',
				},
			],
		})
	})

	it('reports a failed search as unavailable', async () => {
		const result = await createTauriSearch(fakeInvoke({ search: new Error('storage error') })).query('socket', {})

		expect(result).toEqual({ success: false, error: 'unavailable' })
	})
})

describe('createTauriFeedback', () => {
	it('links an issue through link_feedback', async () => {
		const invoke = fakeInvoke({ link_feedback: feedbackDto() })
		const feedback = createTauriFeedback(invoke)

		await feedback.linkIssue('folio', 'fb1', 't1')

		expect(invoke).toHaveBeenCalledWith('link_feedback', {
			project: 'folio',
			feedback: 'fb1',
			ticket: 't1',
		})
	})

	it('maps messages and corrections', async () => {
		const result = await createTauriFeedback(fakeInvoke({ list_feedback: [feedbackDto()] })).list('folio', {})

		expect(result).toMatchObject({
			success: true,
			data: [{ status: 'open', messages: [{ id: 'm1', content: 'Reproduced' }], corrections: [] }],
		})
	})

	it('resolves and dismisses items', async () => {
		const invoke = fakeInvoke({
			resolve_feedback: feedbackDto({ status: 'resolved' }),
			dismiss_feedback: feedbackDto({ status: 'dismissed' }),
		})
		const feedback = createTauriFeedback(invoke)

		const resolved = await feedback.resolve('folio', 'fb1')
		expect(invoke).toHaveBeenCalledWith('resolve_feedback', { project: 'folio', feedback: 'fb1' })
		expect(resolved.success && resolved.data.status).toBe('resolved')

		const dismissed = await feedback.dismiss('folio', 'fb1')
		expect(invoke).toHaveBeenCalledWith('dismiss_feedback', { project: 'folio', feedback: 'fb1' })
		expect(dismissed.success && dismissed.data.status).toBe('dismissed')
	})

	it('reopens an item through the reopen_feedback command', async () => {
		const invoke = fakeInvoke({ reopen_feedback: feedbackDto({ status: 'open' }) })

		const reopened = await createTauriFeedback(invoke).reopen('folio', 'fb1')

		expect(invoke).toHaveBeenCalledWith('reopen_feedback', { project: 'folio', feedback: 'fb1' })
		expect(reopened.success && reopened.data.status).toBe('open')
	})
})

describe('createTauriEvents', () => {
	it('maps ticket events to the domain shape', async () => {
		const result = await createTauriEvents(fakeInvoke({ list_ticket_events: [eventDto()] })).forTicket('folio', 't1')

		expect(result).toMatchObject({
			success: true,
			data: [{ kind: 'status', from: 'open', to: 'in_progress', at: new Date('2026-12-02T10:00:00Z') }],
		})
	})
})

describe('createTauriEntries creation', () => {
	it('creates an entry through the create_entry command', async () => {
		const dto = {
			id: 'new-doc',
			project_id: 'folio',
			ticket_id: null,
			plan_id: null,
			kind: 'doc' as const,
			slug: 'runbook',
			title: 'Runbook',
			body: 'Restart it.',
			branch: '',
			pr: '',
			external_ref: '',
			outcome: null,
			created_by: '',
			tags: ['ops'],
			created_at: '2026-12-03T10:00:00Z',
			updated_at: '2026-12-03T10:00:00Z',
		}
		const invoke = fakeInvoke({ create_entry: dto })
		const entries = createTauriEntries(invoke)

		const created = await entries.create('folio', {
			kind: 'doc',
			title: 'Runbook',
			body: 'Restart it.',
			tags: ['ops'],
		})

		expect(invoke).toHaveBeenCalledWith('create_entry', {
			project: 'folio',
			draft: { kind: 'doc', title: 'Runbook', body: 'Restart it.', tags: ['ops'] },
		})
		expect(created.success && created.data.slug).toBe('runbook')
	})
})

describe('createTauriEntries filtering', () => {
	const entry = (overrides: Partial<EntryDto> = {}): EntryDto => ({
		id: 'e1',
		project_id: 'p1',
		ticket_id: null,
		plan_id: null,
		kind: 'doc',
		slug: 'architecture',
		title: 'Architecture',
		body: 'Body',
		branch: '',
		pr: '',
		external_ref: '',
		outcome: null,
		created_by: '',
		tags: [],
		created_at: '2026-12-01T10:00:00Z',
		updated_at: '2026-12-01T10:00:00Z',
		updated_by: '',
		archived: false,
		archived_at: null,
		archived_by: '',
		...overrides,
	})

	it('passes the kind and target filters to the command', async () => {
		const invoke = fakeInvoke({ list_entries: [entry({ outcome: 'succeeded' })] })

		const result = await createTauriEntries(invoke).list('folio', { kind: 'handoff', ticket: 't1' })

		expect(invoke).toHaveBeenCalledWith('list_entries', {
			project: 'folio',
			ticket: 't1',
			plan: null,
			kind: 'handoff',
		})
		expect(result.success && result.data[0]?.outcome).toBe('succeeded')
	})

	it('reports a missing project', async () => {
		const result = await createTauriEntries(fakeInvoke({ list_entries: new Error('not found: project') })).list(
			'gone',
			{},
		)

		expect(result).toEqual({ success: false, error: EntriesError.NotFound })
	})
})

const interviewDto = (overrides: Partial<InterviewDto> = {}): InterviewDto => ({
	id: 'i1',
	project_id: 'p1',
	slug: 'how-dense',
	topic: 'How dense does the graph get',
	status: 'active',
	ticket_id: 't1',
	terms: [{ term: 'barycentre', definition: 'Average of neighbours', avoid: [] }],
	questions: [
		{
			id: 'q1',
			round: 1,
			deps: [],
			title: 'Does it need a library?',
			body: 'At 200 nodes?',
			options: [{ key: 'no', text: 'No' }],
			recommendation: { option: 'no', why: 'Forty is enough' },
			status: 'open',
			durable: false,
			answer: null,
			thread: [{ role: 'agent', body: 'Benchmarked', at: '2026-12-02T10:00:00Z' }],
		},
	],
	created_by: 'demo',
	finished_at: null,
	created_at: '2026-12-01T10:00:00Z',
	updated_at: '2026-12-02T10:00:00Z',
	...overrides,
})

describe('createTauriInterviews', () => {
	it('lists interviews with their questions and thread', async () => {
		const invoke = fakeInvoke({ list_interviews: [interviewDto()] })

		const result = await createTauriInterviews(invoke).list('folio')

		expect(invoke).toHaveBeenCalledWith('list_interviews', { project: 'folio', status: null })
		expect(result).toMatchObject({
			success: true,
			data: [
				{
					slug: 'how-dense',
					ticketId: 't1',
					questions: [
						{
							id: 'q1',
							recommendation: { option: 'no', why: 'Forty is enough' },
							thread: [{ role: 'agent', at: new Date('2026-12-02T10:00:00Z') }],
						},
					],
				},
			],
		})
	})

	it('sends an answer as one field and maps the saved interview', async () => {
		const invoke = fakeInvoke({
			answer_interview_question: interviewDto({
				questions: [
					{
						...interviewDto().questions[0]!,
						status: 'answered',
						answer: { kind: 'option', option: 'no', text: null },
					},
				],
			}),
		})

		const result = await createTauriInterviews(invoke).answer('folio', 'how-dense', 'q1', { option: 'no' })

		expect(invoke).toHaveBeenCalledWith('answer_interview_question', {
			project: 'folio',
			interview: 'how-dense',
			question: 'q1',
			option: 'no',
			text: null,
		})
		expect(result.success && result.data.questions[0]?.answer?.option).toBe('no')
	})

	it('completes an interview', async () => {
		const invoke = fakeInvoke({ complete_interview: interviewDto({ status: 'completed' }) })

		const result = await createTauriInterviews(invoke).complete('folio', 'how-dense')

		expect(invoke).toHaveBeenCalledWith('complete_interview', { project: 'folio', interview: 'how-dense' })
		expect(result.success && result.data.status).toBe('completed')
	})

	it('reports a missing interview', async () => {
		const result = await createTauriInterviews(fakeInvoke({ show_interview: new Error('not found: interview') })).get(
			'folio',
			'gone',
		)

		expect(result).toEqual({ success: false, error: InterviewsError.NotFound })
	})
})
