import { durableAnswers, type Interview, openQuestions } from '@thom/desktop-core/domain/interview'
import { isQuestionTicket } from '@thom/desktop-core/domain/ticket'
import { InterviewsError, type InterviewsPort } from '@thom/desktop-core/ports/interviews'
import { err, ok } from '@thom/safe-return'
import { hoursBefore } from './clock'
import { DEMO_TICKETS } from './tickets'

const DEMO_INTERVIEWS: readonly Interview[] = [
	{
		id: 'interview-how-dense',
		projectId: 'folio',
		slug: 'how-dense',
		topic: 'How dense does the graph get',
		status: 'active',
		ticketId: 'how-dense-does-the-graph-get',
		terms: [
			{
				term: 'barycentre',
				definition: 'The average position of a node’s neighbours, used to order a rank.',
				avoid: ['center of mass'],
			},
		],
		questions: [
			{
				id: 'q1',
				round: 1,
				deps: [],
				title: 'Does the map need a layout library?',
				body: 'A hand-rolled pass handles a dozen children. Where does it stop being readable?',
				options: [
					{ key: 'yes', text: 'Yes, embed a graph library' },
					{ key: 'no', text: 'No, keep the hand-rolled pass' },
				],
				recommendation: {
					option: 'no',
					why: 'Real maps in this workspace top out around 12 children, so ~40 is enough headroom.',
				},
				status: 'answered',
				durable: true,
				answer: { kind: 'option', option: 'no' },
				thread: [
					{
						role: 'agent',
						body: 'Generated maps at 10, 50 and 200 children. Up to ~40 the barycentre pass keeps edges nearly vertical.',
						at: hoursBefore(5),
					},
				],
			},
			{
				id: 'q2',
				round: 1,
				deps: [],
				title: 'Where should the map live?',
				body: 'The tree, the ticket detail or its own full-page view.',
				options: [
					{ key: 'detail-tab', text: 'A tab on the ticket' },
					{ key: 'full-page', text: 'A full-page view' },
				],
				recommendation: {
					option: 'detail-tab',
					why: 'The map is read beside the ticket, not instead of it.',
				},
				status: 'open',
				durable: false,
				thread: [],
			},
			{
				id: 'q3',
				round: 2,
				deps: ['q2'],
				title: 'What counts as out of scope?',
				body: 'Cancelled children stay visible in the ledger, not on the canvas.',
				options: [
					{ key: 'ledger', text: 'Keep them in the ledger' },
					{ key: 'hide', text: 'Hide them entirely' },
				],
				status: 'open',
				durable: false,
				thread: [],
			},
		],
		createdBy: 'demo',
		createdAt: hoursBefore(8),
		updatedAt: hoursBefore(2),
	},
	{
		id: 'interview-graph-scope',
		projectId: 'folio',
		slug: 'graph-scope',
		topic: 'What the graph view covers first',
		status: 'active',
		ticketId: 'plan-the-graph-view',
		terms: [],
		questions: [
			{
				id: 'q1',
				round: 1,
				deps: [],
				title: 'Which tickets does the first version draw?',
				body: 'The direct children of a ticket, or the whole tree below it.',
				options: [
					{ key: 'children', text: 'The direct children' },
					{ key: 'tree', text: 'The whole tree' },
				],
				status: 'answered',
				durable: true,
				answer: { kind: 'option', option: 'children' },
				thread: [],
			},
		],
		createdBy: 'demo',
		createdAt: hoursBefore(6),
		updatedAt: hoursBefore(4),
	},
]

const createFixtureInterviews = (seed: readonly Interview[] = DEMO_INTERVIEWS): InterviewsPort => {
	let interviews = seed
	const save = (next: Interview): Interview => {
		interviews = interviews.map(interview => (interview.id === next.id ? next : interview))
		return next
	}
	const find = (project: string, reference: string) =>
		interviews.find(
			interview => interview.projectId === project && (interview.slug === reference || interview.id === reference),
		)
	const updateQuestion = (
		project: string,
		reference: string,
		questionId: string,
		change: (question: Interview['questions'][number]) => Interview['questions'][number],
	) => {
		const interview = find(project, reference)
		if (!interview) return err(InterviewsError.NotFound)
		const question = interview.questions.find(item => item.id === questionId)
		if (!question) return err(InterviewsError.NotFound)
		return ok(
			save({
				...interview,
				questions: interview.questions.map(item => (item.id === questionId ? change(item) : item)),
				updatedAt: new Date(),
			}),
		)
	}

	return {
		list: async project => ok(interviews.filter(interview => interview.projectId === project)),
		get: async (project, reference) => {
			const found = find(project, reference)
			return found ? ok(found) : err(InterviewsError.NotFound)
		},
		answer: async (project, reference, questionId, answer) => {
			if (answer.option !== undefined && answer.text !== undefined) return err(InterviewsError.Conflict)
			if (answer.option === undefined && answer.text === undefined) return err(InterviewsError.Invalid)
			const interview = find(project, reference)
			const question = interview?.questions.find(item => item.id === questionId)
			if (!interview || !question) return err(InterviewsError.NotFound)
			if (answer.option !== undefined && !question.options.some(option => option.key === answer.option)) {
				return err(InterviewsError.Invalid)
			}
			return updateQuestion(project, reference, questionId, item => ({
				...item,
				status: 'answered',
				answer: {
					kind: answer.option === undefined ? 'text' : 'option',
					...(answer.option === undefined ? {} : { option: answer.option }),
					...(answer.text === undefined ? {} : { text: answer.text }),
				},
			}))
		},
		skip: async (project, reference, questionId) =>
			updateQuestion(project, reference, questionId, item => ({ ...item, status: 'skipped' })),
		complete: async (project, reference) => {
			const interview = find(project, reference)
			if (!interview) return err(InterviewsError.NotFound)
			return ok(save({ ...interview, status: 'completed', finishedAt: new Date(), updatedAt: new Date() }))
		},
		finish: async (project, reference, input) => {
			const interview = find(project, reference)
			if (!interview) return err(InterviewsError.NotFound)
			const ticket = interview.ticketId ?? ''
			const resolved = DEMO_TICKETS.some(item => item.slug === ticket && isQuestionTicket(item))
			if (resolved && (input.answer.trim() === '' || input.doc.trim() === '')) return err(InterviewsError.Invalid)
			if (interview.status !== 'active' || openQuestions(interview).length > 0) return err(InterviewsError.Conflict)
			return ok({
				interview: save({ ...interview, status: 'completed', finishedAt: new Date(), updatedAt: new Date() }),
				ticket,
				resolved,
				decisions: durableAnswers(interview),
			})
		},
	}
}

export { createFixtureInterviews, DEMO_INTERVIEWS }
