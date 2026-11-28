import type { Result } from '@thom/folio-domain/lib/result'
import type { FeedbackItem, FeedbackKind } from '../domain/feedback'

type FeedbackListOptions = {
	readonly dismissed?: boolean
}

type FeedbackTicket = {
	readonly id: string
	readonly slug: string
}

type FeedbackPort = {
	readonly list: (project: string, options?: FeedbackListOptions) => Promise<Result<readonly FeedbackItem[]>>
	readonly dismiss: (kind: FeedbackKind, id: string) => Promise<Result<void>>
	readonly createTicket: (kind: FeedbackKind, id: string) => Promise<Result<FeedbackTicket>>
}

export type { FeedbackListOptions, FeedbackPort, FeedbackTicket }
