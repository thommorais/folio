import type { Safe } from '@thom/safe-return'
import type { Feedback, FeedbackStatus } from '../domain/feedback'

const FeedbackError = {
	NotFound: 'not-found',
	Unavailable: 'unavailable',
} as const

type FeedbackError = (typeof FeedbackError)[keyof typeof FeedbackError]

type FeedbackListOptions = {
	readonly status?: FeedbackStatus
}

type FeedbackPort = {
	readonly list: (project: string, options: FeedbackListOptions) => Promise<Safe<readonly Feedback[], FeedbackError>>
	readonly get: (project: string, id: string) => Promise<Safe<Feedback, FeedbackError>>
	readonly resolve: (project: string, id: string) => Promise<Safe<Feedback, FeedbackError>>
	readonly dismiss: (project: string, id: string) => Promise<Safe<Feedback, FeedbackError>>
	readonly reopen: (project: string, id: string) => Promise<Safe<Feedback, FeedbackError>>
	readonly linkIssue: (project: string, id: string, ticket?: string) => Promise<Safe<Feedback, FeedbackError>>
}

export { FeedbackError }
export type { FeedbackListOptions, FeedbackPort }
