import type { ReviewRequest } from '@thom/folio-domain/core/domain/needs-you'
import type { ReviewsPort } from '@thom/folio-domain/core/ports/reviews'
import { err, ok } from '@thom/folio-domain/lib/result'
import type { Review } from '../bindings/folio/desktop/internal/adapters/bridge/models'

type ReviewsBridge = {
	readonly list: () => Promise<readonly Review[]>
	readonly on: (listener: () => void) => () => void
}

const toRequest = (review: Review): ReviewRequest => ({
	id: review.id,
	repo: review.repo,
	dir: review.dir,
	goal: review.goal,
	status: review.status,
	at: new Date(review.at),
})

const createReviewsAdapter = (bridge: ReviewsBridge): ReviewsPort => ({
	list: async () => {
		try {
			return ok((await bridge.list()).map(toRequest))
		} catch (error) {
			return err(error instanceof Error ? error : new Error(String(error)))
		}
	},
	subscribe: changed => bridge.on(changed),
})

export { createReviewsAdapter }
