import { FeedbackError, type FeedbackPort } from '@thom/desktop-core/ports/feedback'
import { err, ok } from '@thom/safe-return'
import { type FeedbackDto, toFeedback } from './dto'
import { type CallFailure, call, type Invoke } from './invoke'

const toFeedbackError = (failure: CallFailure): FeedbackError =>
	failure === 'not-found' ? FeedbackError.NotFound : FeedbackError.Unavailable

const createTauriFeedback = (invoke: Invoke): FeedbackPort => ({
	list: async (project, { status }) => {
		const result = await call<FeedbackDto[]>(invoke, 'list_feedback', { project, status: status ?? null })
		return result.success ? ok(result.data.map(toFeedback)) : err(toFeedbackError(result.error))
	},
	get: async (project, feedback) => {
		const result = await call<FeedbackDto>(invoke, 'show_feedback', { project, feedback })
		return result.success ? ok(toFeedback(result.data)) : err(toFeedbackError(result.error))
	},
	resolve: async (project, feedback) => {
		const result = await call<FeedbackDto>(invoke, 'resolve_feedback', { project, feedback })
		return result.success ? ok(toFeedback(result.data)) : err(toFeedbackError(result.error))
	},
	reopen: async (project, feedback) => {
		const result = await call<FeedbackDto>(invoke, 'reopen_feedback', { project, feedback })
		return result.success ? ok(toFeedback(result.data)) : err(toFeedbackError(result.error))
	},
	linkIssue: async (project, feedback, ticket) => {
		const result = await call<FeedbackDto>(invoke, 'link_feedback', { project, feedback, ticket: ticket ?? null })
		return result.success ? ok(toFeedback(result.data)) : err(toFeedbackError(result.error))
	},
	dismiss: async (project, feedback) => {
		const result = await call<FeedbackDto>(invoke, 'dismiss_feedback', { project, feedback })
		return result.success ? ok(toFeedback(result.data)) : err(toFeedbackError(result.error))
	},
})

export { createTauriFeedback }
