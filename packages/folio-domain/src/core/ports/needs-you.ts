import type { Result } from '@thom/folio-domain/lib/result'
import type { NeedsYouSources } from '../domain/needs-you'

type NeedsYouPort = {
	readonly list: () => Promise<Result<NeedsYouSources>>
}

export type { NeedsYouPort }
