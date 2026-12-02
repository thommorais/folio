import { useEffect, useState } from 'react'
import type { ReviewRequest } from '@thom/folio-domain/core/domain/needs-you'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useContainer } from './container'

type ReviewsState =
	| { readonly status: typeof Status.Idle }
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly reviews: readonly ReviewRequest[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

const useReviews = (): ReviewsState => {
	const { reviews } = useContainer()
	const [state, setState] = useState<ReviewsState>(reviews ? { status: Status.Loading } : { status: Status.Idle })

	useEffect(() => {
		if (!reviews) return

		let generation = 0
		const load = () => {
			const current = ++generation
			void reviews.list().then(result => {
				if (current !== generation) return
				setState(
					result.success
						? { status: Status.Ready, reviews: result.value }
						: { status: Status.Failed, message: result.error.message },
				)
			})
		}

		load()
		const unsubscribe = reviews.subscribe(load)

		return () => {
			generation++
			unsubscribe()
		}
	}, [reviews])

	return state
}

export { useReviews }
export type { ReviewsState }
