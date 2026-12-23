import type { Safe } from '@thom/safe-return'
import type { CheckRun, WaitingReview } from '../domain/check'

const ChecksError = {
	Unavailable: 'unavailable',
} as const

type ChecksError = (typeof ChecksError)[keyof typeof ChecksError]

type ChecksPort = {
	readonly list: () => Promise<Safe<readonly CheckRun[], ChecksError>>
	readonly available: () => Promise<Safe<boolean, ChecksError>>
	readonly reviews: () => Promise<Safe<readonly WaitingReview[], ChecksError>>
	readonly watch: (changed: () => void) => () => void
	readonly run: () => Promise<Safe<CheckRun, ChecksError>>
}

export { ChecksError }
export type { ChecksPort }
