import type { Safe } from '@thom/safe-return'
import type { RecentRecord } from '../domain/activity'
import type { Entry } from '../domain/entry'

const EntriesError = {
	NotFound: 'not-found',
	Unavailable: 'unavailable',
} as const

type EntriesError = (typeof EntriesError)[keyof typeof EntriesError]

type EntriesPort = {
	readonly forTicket: (project: string, ticket: string) => Promise<Safe<readonly Entry[], EntriesError>>
	readonly recent: (limit: number) => Promise<Safe<readonly RecentRecord[], EntriesError>>
}

export { EntriesError }
export type { EntriesPort }
