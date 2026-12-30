import type { Safe } from '@thom/safe-return'
import type { Session, SessionDetail } from '../domain/session'

const SessionsError = {
	NotFound: 'not-found',
	Invalid: 'invalid',
	Unavailable: 'unavailable',
} as const

type SessionsError = (typeof SessionsError)[keyof typeof SessionsError]

type SessionsPort = {
	readonly list: (project: string) => Promise<Safe<readonly Session[], SessionsError>>
	readonly get: (project: string, reference: string) => Promise<Safe<SessionDetail, SessionsError>>
	readonly attach: (project: string, reference: string, ticket: string) => Promise<Safe<Session, SessionsError>>
	readonly summarize: (project: string, reference: string) => Promise<Safe<void, SessionsError>>
}

export { SessionsError }
export type { SessionsPort }
