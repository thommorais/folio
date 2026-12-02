import { act, renderHook, waitFor } from '@testing-library/react'
import type { FeedbackItem } from '@thom/folio-domain/core/domain/feedback'
import type { NeedsYouSources, ReviewRequest } from '@thom/folio-domain/core/domain/needs-you'
import type { VerifyRun } from '@thom/folio-domain/core/domain/verify-run'
import type { ReviewsPort } from '@thom/folio-domain/core/ports/reviews'
import type { RunsPort } from '@thom/folio-domain/core/ports/runs'
import { Status } from '@thom/folio-domain/lib/async-status'
import { err, ok } from '@thom/folio-domain/lib/result'
import { signalOf } from '@thom/folio-ui/test/signal'
import { describe, expect, it, vi } from 'vitest'
import { type Container, ContainerProvider } from './container'
import { useNeedsYou } from './use-needs-you'

const project = { client: 'acme', domain: 'web', slug: 'folio', name: 'Folio' }

const thread = (id: string): FeedbackItem => ({
	kind: 'thread',
	id,
	host: 'app.acme.test',
	page: '/',
	status: 'open',
	issueId: undefined,
	author: undefined,
	createdAt: new Date('2026-12-01T09:00:00Z'),
	summary: id,
	messages: [],
	corrections: [],
})

const failedRun = (id: string): VerifyRun => ({
	id,
	repo: 'git@github.com:thom/folio.git',
	path: '',
	goal: id,
	startedAt: new Date('2026-12-01T10:00:00Z'),
	finishedAt: new Date('2026-12-01T10:05:00Z'),
	checks: [],
	judgments: [],
	finished: true,
	failed: true,
	lost: false,
})

const sourcesOf = (ids: readonly string[]): NeedsYouSources => ({
	interviews: [],
	handoffs: [],
	feedback: ids.map(id => ({ project, item: thread(id) })),
})

const runsOf = (initial: Awaited<ReturnType<RunsPort['list']>>) => {
	let current = initial
	const listeners = new Set<(run: VerifyRun) => void>()
	const port: RunsPort = {
		list: async () => current,
		subscribe: changed => {
			listeners.add(changed)
			return () => listeners.delete(changed)
		},
	}
	const change = (next: typeof initial, changed: VerifyRun) =>
		act(async () => {
			current = next
			for (const listener of listeners) listener(changed)
		})
	return { port, change }
}

const request = (id: string): ReviewRequest => ({
	id,
	repo: 'git@github.com:thom/folio.git',
	dir: '/src/folio',
	goal: id,
	status: 'awaiting_human',
	at: new Date('2026-12-01T11:00:00Z'),
})

const reviewsOf = (initial: Awaited<ReturnType<ReviewsPort['list']>>) => {
	let current = initial
	const listeners = new Set<() => void>()
	const port: ReviewsPort = {
		list: async () => current,
		subscribe: changed => {
			listeners.add(changed)
			return () => listeners.delete(changed)
		},
	}
	const change = (next: typeof initial) =>
		act(async () => {
			current = next
			for (const listener of listeners) listener()
		})
	return { port, change }
}

const setup = (feedbackIds: readonly string[], runs?: RunsPort, reviews?: ReviewsPort) => {
	let served = feedbackIds
	const handoffs = signalOf()
	const signals = {
		interviews: signalOf().signal,
		handoffs: handoffs.signal,
		issues: signalOf().signal,
		threads: signalOf().signal,
		docs: signalOf().signal,
	}
	const list = vi.fn(async () => ok(sourcesOf(served)))
	const container = {
		needsYou: { list },
		runs,
		reviews,
		live: { needsYou: signals },
	} as unknown as Container
	const wrapper = ({ children }: { readonly children: React.ReactNode }) => (
		<ContainerProvider container={container}>{children}</ContainerProvider>
	)

	return {
		wrapper,
		changeHandoffs: handoffs.change,
		serve: (next: readonly string[]) => {
			served = next
		},
	}
}

const keys = (state: ReturnType<typeof useNeedsYou>) => (state.status === Status.Ready ? state.items.map(item => item.key) : [])

describe('useNeedsYou', () => {
	it('lists the server items alone where there are no runs', async () => {
		const io = setup(['f1'])

		const { result } = renderHook(() => useNeedsYou(), { wrapper: io.wrapper })

		await waitFor(() => expect(keys(result.current)).toEqual(['feedback:thread:f1']))
	})

	it('adds the failed runs and follows a change to the runs', async () => {
		const runs = runsOf(ok([]))
		const io = setup(['f1'], runs.port)

		const { result } = renderHook(() => useNeedsYou(), { wrapper: io.wrapper })
		await waitFor(() => expect(keys(result.current)).toEqual(['feedback:thread:f1']))

		await runs.change(ok([failedRun('r1')]), failedRun('r1'))

		await waitFor(() => expect(keys(result.current)).toEqual(['run:r1', 'feedback:thread:f1']))
	})

	it('reads the server again when a handoff changes', async () => {
		const io = setup(['f1'])

		const { result } = renderHook(() => useNeedsYou(), { wrapper: io.wrapper })
		await waitFor(() => expect(keys(result.current)).toEqual(['feedback:thread:f1']))

		io.serve(['f2'])
		await io.changeHandoffs()

		await waitFor(() => expect(keys(result.current)).toEqual(['feedback:thread:f2']))
	})

	it('fails with the run list error', async () => {
		const runs = runsOf(err(new Error('The verify socket is down.')))
		const io = setup(['f1'], runs.port)

		const { result } = renderHook(() => useNeedsYou(), { wrapper: io.wrapper })

		await waitFor(() =>
			expect(result.current).toEqual({ status: Status.Failed, message: 'The verify socket is down.' }),
		)
	})

	it('adds the reviews that wait on the human and follows their changes', async () => {
		const reviews = reviewsOf(ok([]))
		const io = setup(['f1'], undefined, reviews.port)

		const { result } = renderHook(() => useNeedsYou(), { wrapper: io.wrapper })
		await waitFor(() => expect(keys(result.current)).toEqual(['feedback:thread:f1']))

		await reviews.change(ok([request('rv_a')]))

		await waitFor(() => expect(keys(result.current)).toEqual(['review:rv_a', 'feedback:thread:f1']))
	})

	it('fails with the review list error', async () => {
		const reviews = reviewsOf(err(new Error('The desktop has no reviews.')))
		const io = setup(['f1'], undefined, reviews.port)

		const { result } = renderHook(() => useNeedsYou(), { wrapper: io.wrapper })

		await waitFor(() =>
			expect(result.current).toEqual({ status: Status.Failed, message: 'The desktop has no reviews.' }),
		)
	})
})
