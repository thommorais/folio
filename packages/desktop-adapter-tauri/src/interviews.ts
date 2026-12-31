import { InterviewsError, type InterviewsPort } from '@thom/desktop-core/ports/interviews'
import { err, ok } from '@thom/safe-return'
import { type InterviewDto, toInterview } from './dto'
import { type CallFailure, call, type Invoke } from './invoke'

const toInterviewsError = (failure: CallFailure): InterviewsError =>
	failure === 'not-found'
		? InterviewsError.NotFound
		: failure === 'conflict'
			? InterviewsError.Conflict
			: failure === 'invalid'
				? InterviewsError.Invalid
				: InterviewsError.Unavailable

const createTauriInterviews = (invoke: Invoke): InterviewsPort => ({
	list: async project => {
		const result = await call<InterviewDto[]>(invoke, 'list_interviews', { project, status: null })
		return result.success ? ok(result.data.map(toInterview)) : err(toInterviewsError(result.error))
	},
	get: async (project, interview) => {
		const result = await call<InterviewDto>(invoke, 'show_interview', { project, interview })
		return result.success ? ok(toInterview(result.data)) : err(toInterviewsError(result.error))
	},
	answer: async (project, interview, question, answer) => {
		const result = await call<InterviewDto>(invoke, 'answer_interview_question', {
			project,
			interview,
			question,
			option: answer.option ?? null,
			text: answer.text ?? null,
		})
		return result.success ? ok(toInterview(result.data)) : err(toInterviewsError(result.error))
	},
	skip: async (project, interview, question) => {
		const result = await call<InterviewDto>(invoke, 'skip_interview_question', { project, interview, question })
		return result.success ? ok(toInterview(result.data)) : err(toInterviewsError(result.error))
	},
	complete: async (project, interview) => {
		const result = await call<InterviewDto>(invoke, 'complete_interview', { project, interview })
		return result.success ? ok(toInterview(result.data)) : err(toInterviewsError(result.error))
	},
	finish: async (project, interview, input) => {
		const result = await call<{ interview: InterviewDto; ticket: string; resolved: boolean; decisions: number }>(
			invoke,
			'finish_interview',
			{
				project,
				interview,
				answer: input.answer,
				doc: input.doc,
			},
		)
		return result.success
			? ok({ ...result.data, interview: toInterview(result.data.interview) })
			: err(toInterviewsError(result.error))
	},
})

export { createTauriInterviews }
