import type { Result } from '@thom/folio-domain/lib/result'
import type { ShareId, ShareLink, ShareTarget } from '../domain/share'

type ShareLinksPort = {
	readonly list: (target: ShareTarget) => Promise<Result<ReadonlyArray<ShareLink>>>
	readonly create: (target: ShareTarget, label: string) => Promise<Result<ShareLink>>
	readonly revoke: (id: ShareId) => Promise<Result<void>>
}

export type { ShareLinksPort }
