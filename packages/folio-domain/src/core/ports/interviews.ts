import type { Result } from '@thom/folio-domain/lib/result'
import type { Interview, SendAction, Sent } from '../domain/interview'

type InterviewsPort = {
	readonly current: (issueId: string) => Promise<Result<Interview>>
	readonly send: (issueId: string, actions: readonly SendAction[]) => Promise<Result<Sent>>
}

export type { InterviewsPort }
