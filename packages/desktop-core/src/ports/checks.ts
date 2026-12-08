import type { Safe } from '@thom/safe-return'
import type { CheckRun } from '../domain/check'

const ChecksError = {
	Unavailable: 'unavailable',
} as const

type ChecksError = (typeof ChecksError)[keyof typeof ChecksError]

type ChecksPort = {
	readonly list: () => Promise<Safe<readonly CheckRun[], ChecksError>>
	readonly available: () => Promise<Safe<boolean, ChecksError>>
	readonly run: () => Promise<Safe<CheckRun, ChecksError>>
}

export { ChecksError }
export type { ChecksPort }
