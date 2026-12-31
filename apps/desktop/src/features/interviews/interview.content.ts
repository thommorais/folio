import { type Dictionary, insert, t } from 'intlayer'

const interviewContent = {
	key: 'interview',
	content: {
		title: t({ en: 'Interviews' }),
		hint: t({ en: 'decision rooms attached to a ticket' }),
		empty: t({ en: 'No interviews in this project.' }),
		emptyDetail: t({ en: 'An interview is proposed by an agent, then answered here or from the CLI.' }),
		noQuestions: t({ en: 'This interview has no questions yet.' }),
		loadFailed: t({ en: 'Could not load the interviews.' }),
		backToInterviews: t({ en: 'Interviews' }),
		settled: t({ en: insert('{{settled}} of {{total}} settled') }),
		finish: t({ en: 'Finish' }),
		finishing: t({ en: 'Finishing…' }),
		finishTitle: t({ en: 'Finish this interview' }),
		finishEffect: t({
			en: insert(
				'This resolves the ticket. Durable questions answered: {{count}}. Each one becomes a proposed decision.',
			),
		}),
		finishKeeps: t({
			en: insert(
				'The ticket stays open. Durable questions answered: {{count}}. Each one becomes a proposed decision. The agent cannot add another round after this.',
			),
		}),
		finishBlocked: t({ en: insert('Answer or skip every question first. Still open: {{count}}.') }),
		finalAnswer: t({ en: 'Final answer' }),
		finalAnswerPlaceholder: t({ en: 'The answer that resolves the ticket…' }),
		finalDoc: t({ en: 'Design document' }),
		finalDocPlaceholder: t({ en: 'Markdown, kept on the ticket as its resolution…' }),
		cancel: t({ en: 'Cancel' }),
		finished: t({ en: insert('The ticket is resolved. Decisions proposed: {{count}}.') }),
		finishedOpen: t({
			en: insert('The interview is finished and the ticket stays open. Decisions proposed: {{count}}.'),
		}),
		settledTitle: t({ en: 'Every question is settled' }),
		settledDetail: t({
			en: 'Your answers are saved. Tell the agent that you are done. It reads them, then adds another round or finishes the interview.',
		}),
		openDecisions: t({ en: 'Open decisions' }),
		finishErrors: {
			conflict: t({
				en: 'The interview cannot be finished. Check that it is still active and that its ticket is not cancelled.',
			}),
			invalid: t({ en: 'Write the final answer and the design document.' }),
			'not-found': t({ en: 'The interview or its ticket no longer exists.' }),
			unavailable: t({ en: 'The interview was not finished. Try again.' }),
		},
		round: t({ en: insert('Round {{round}}') }),
		question: t({ en: insert('Round {{round}} · question {{number}}') }),
		recommended: t({ en: 'recommended' }),
		why: t({ en: insert('Recommended: {{option}}. {{why}}') }),
		answer: t({ en: 'Answer' }),
		answerPlaceholder: t({ en: 'Answer in your words, or pick an option…' }),
		send: t({ en: 'Send answer' }),
		sending: t({ en: 'Sending…' }),
		skip: t({ en: 'Skip' }),
		skipping: t({ en: 'Skipping…' }),
		thread: t({ en: 'Discussion' }),
		noThread: t({ en: 'No discussion yet.' }),
		terms: t({ en: 'Terms' }),
		noTerms: t({ en: 'No terms defined.' }),
		answered: t({ en: 'Answered' }),
		skipped: t({ en: 'Skipped' }),
		open: t({ en: 'Open' }),
		status: {
			active: t({ en: 'Active' }),
			completed: t({ en: 'Completed' }),
			abandoned: t({ en: 'Abandoned' }),
		},
		goneTitle: t({ en: 'This interview no longer exists' }),
		goneDetail: t({ en: 'It may have been completed or removed. The project still lists the other interviews.' }),
		errors: {
			conflict: t({
				en: 'That answer cannot be sent. The question may be settled already, or the interview may be closed.',
			}),
			invalid: t({ en: 'That answer is not valid.' }),
			'not-found': t({ en: 'This question no longer exists.' }),
			unavailable: t({ en: 'The answer was not saved. Try again.' }),
		},
		ticketLink: t({ en: 'Open ticket' }),
		count: t({ en: insert('{{count}} open') }),
	},
} satisfies Dictionary

export default interviewContent
