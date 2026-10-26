import type { Result } from '@thom/folio-domain/lib/result'
import type { SharedItem } from '../domain/share'

type SharesPort = {
	readonly open: (token: string) => Promise<Result<SharedItem | undefined>>
}

export type { SharesPort }
