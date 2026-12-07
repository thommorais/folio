import type { Safe } from '@thom/safe-return'
import type { InboxItem } from '../domain/activity'

const InboxError = {
	Unavailable: 'unavailable',
} as const

type InboxError = (typeof InboxError)[keyof typeof InboxError]

type InboxPort = {
	readonly list: () => Promise<Safe<readonly InboxItem[], InboxError>>
}

export { InboxError }
export type { InboxPort }
