import type { Sent, StagedMap } from '../domain/interview'

type Drafts = Readonly<Record<string, { readonly text?: string; readonly thread?: string }>>

type InterviewSession = {
	readonly staged: StagedMap
	readonly sent?: Sent
	readonly drafts: Drafts
}

type InterviewSessionPort = {
	readonly read: (id: string) => InterviewSession
	readonly write: (id: string, session: InterviewSession) => void
}

export type { Drafts, InterviewSession, InterviewSessionPort }
