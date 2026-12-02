import { describe, expect, it, vi } from 'vitest'
import { Review } from '../bindings/folio/desktop/internal/adapters/bridge/models'
import { createReviewsAdapter } from './reviews-adapter'

const wire = new Review({
	id: 'rv_a',
	repo: 'git@github.com:thom/folio.git',
	dir: '/src/folio',
	goal: 'gate',
	status: 'awaiting_human',
	at: '2026-12-02T10:00:00Z',
})

describe('createReviewsAdapter', () => {
	it('lists the waiting reviews as review requests', async () => {
		const reviews = createReviewsAdapter({ list: async () => [wire], on: () => () => {} })

		expect(await reviews.list()).toEqual({
			success: true,
			value: [
				{
					id: 'rv_a',
					repo: 'git@github.com:thom/folio.git',
					dir: '/src/folio',
					goal: 'gate',
					status: 'awaiting_human',
					at: new Date('2026-12-02T10:00:00Z'),
				},
			],
		})
	})

	it('fails with the bridge error', async () => {
		const reviews = createReviewsAdapter({ list: async () => Promise.reject(new Error('no bridge')), on: () => () => {} })

		expect(await reviews.list()).toMatchObject({ success: false, error: { message: 'no bridge' } })
	})

	it('calls back on each change and stops when unsubscribed', () => {
		let emit: () => void = () => {}
		const off = vi.fn()
		const reviews = createReviewsAdapter({
			list: async () => [],
			on: listener => {
				emit = listener
				return off
			},
		})
		const changed = vi.fn()

		const unsubscribe = reviews.subscribe(changed)
		emit()
		unsubscribe()

		expect(changed).toHaveBeenCalledTimes(1)
		expect(off).toHaveBeenCalled()
	})
})
