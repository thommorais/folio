import type { Session, SessionDetail, SessionStatus } from '@thom/desktop-core/domain/session'
import { SessionsError, type SessionsPort } from '@thom/desktop-core/ports/sessions'
import { err, ok } from '@thom/safe-return'
import { type CallFailure, call, type Invoke } from './invoke'

type SessionDto = {
	readonly id: string
	readonly source_session_id: string
	readonly agent: string
	readonly title: string
	readonly ticket: string | null
	readonly git_branch: string
	readonly model: string
	readonly started_at: string
	readonly ended_at: string | null
	readonly status: SessionStatus
	readonly event_count: number
	readonly capture: Session['capture']
}

type SessionDetailDto = {
	readonly session: SessionDto
	readonly events: readonly {
		readonly seq: number
		readonly kind: string
		readonly actor: string
		readonly at: string
		readonly payload: Record<string, unknown> | null
		readonly sidechain: boolean
	}[]
}

const toSession = (dto: SessionDto): Session => ({
	id: dto.id,
	sourceId: dto.source_session_id,
	agent: dto.agent,
	title: dto.title,
	ticket: dto.ticket ?? undefined,
	branch: dto.git_branch,
	model: dto.model,
	startedAt: new Date(dto.started_at),
	endedAt: dto.ended_at === null ? undefined : new Date(dto.ended_at),
	status: dto.status,
	eventCount: dto.event_count,
	capture: dto.capture,
})

const toDetail = (dto: SessionDetailDto): SessionDetail => ({
	session: toSession(dto.session),
	events: dto.events.map(event => ({ ...event, at: new Date(event.at), payload: event.payload ?? {} })),
})

const toSessionsError = (failure: CallFailure): SessionsError =>
	failure === 'not-found'
		? SessionsError.NotFound
		: failure === 'invalid'
			? SessionsError.Invalid
			: SessionsError.Unavailable

const createTauriSessions = (invoke: Invoke): SessionsPort => ({
	list: async project => {
		const result = await call<SessionDto[]>(invoke, 'list_sessions', { project })
		return result.success ? ok(result.data.map(toSession)) : err(toSessionsError(result.error))
	},
	get: async (project, reference) => {
		const result = await call<SessionDetailDto>(invoke, 'show_session', { project, reference })
		return result.success ? ok(toDetail(result.data)) : err(toSessionsError(result.error))
	},
	attach: async (project, reference, ticket) => {
		const result = await call<SessionDto>(invoke, 'attach_session', { project, reference, ticket })
		return result.success ? ok(toSession(result.data)) : err(toSessionsError(result.error))
	},
	summarize: async (project, reference) => {
		const result = await call<unknown>(invoke, 'summarize_session', { project, reference })
		return result.success ? ok(undefined) : err(toSessionsError(result.error))
	},
})

export { createTauriSessions }
