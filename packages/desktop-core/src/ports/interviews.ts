import type { Safe } from '@thom/safe-return'
import type { Interview } from '../domain/interview'

const InterviewsError = {
	NotFound: 'not-found',
	Conflict: 'conflict',
	Invalid: 'invalid',
	Unavailable: 'unavailable',
} as const

type InterviewsError = (typeof InterviewsError)[keyof typeof InterviewsError]

type InterviewAnswerInput = {
	readonly option?: string
	readonly text?: string
}

type InterviewFinishInput = {
	readonly answer: string
	readonly doc: string
}

type FinishedInterview = {
	readonly interview: Interview
	readonly ticket: string
	readonly resolved: boolean
	readonly decisions: number
}

type InterviewsPort = {
	readonly list: (project: string) => Promise<Safe<readonly Interview[], InterviewsError>>
	readonly get: (project: string, interview: string) => Promise<Safe<Interview, InterviewsError>>
	readonly answer: (
		project: string,
		interview: string,
		question: string,
		answer: InterviewAnswerInput,
	) => Promise<Safe<Interview, InterviewsError>>
	readonly skip: (project: string, interview: string, question: string) => Promise<Safe<Interview, InterviewsError>>
	readonly complete: (project: string, interview: string) => Promise<Safe<Interview, InterviewsError>>
	readonly finish: (
		project: string,
		interview: string,
		input: InterviewFinishInput,
	) => Promise<Safe<FinishedInterview, InterviewsError>>
}

export { InterviewsError }
export type { FinishedInterview, InterviewAnswerInput, InterviewFinishInput, InterviewsPort }
