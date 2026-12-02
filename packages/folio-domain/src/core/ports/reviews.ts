import type { ReviewRequest } from '@thom/folio-domain/core/domain/needs-you'
import type { Result } from '@thom/folio-domain/lib/result'

type ReviewsPort = {
	readonly list: () => Promise<Result<readonly ReviewRequest[]>>
	readonly subscribe: (changed: () => void) => () => void
}

export type { ReviewsPort }
