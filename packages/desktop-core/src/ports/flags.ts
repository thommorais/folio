import type { Safe } from '@thom/safe-return'
import type { Flag } from '../domain/flag'

type FlagsPort = {
	readonly list: (project: string) => Promise<Safe<readonly Flag[], 'unavailable'>>
}

export type { FlagsPort }
