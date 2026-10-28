import { renderHook, waitFor } from '@testing-library/react'
import { FEEDBACK_KIND, type FeedbackItem } from '@thom/folio-domain/core/domain/feedback'
import type { FeedbackPort } from '@thom/folio-domain/core/ports/feedback'
import { Status } from '@thom/folio-domain/lib/async-status'
import { ok } from '@thom/folio-domain/lib/result'
import { signalOf } from '@thom/folio-ui/test/signal'
import { describe, expect, it, vi } from 'vitest'
import { type Container, ContainerProvider } from './container'
import { useFeedback } from './use-feedback'

const REF = 'acme/web/p1'

const item = (id: string): FeedbackItem => ({
	kind: FEEDBACK_KIND.THREAD,
	id,
	host: 'example.com',
	page: '/',
	status: 'open',
	issueId: undefined,
	author: undefined,
	createdAt: new Date(0),
	summary: id,
	messages: [],
	corrections: [],
})

const setup = (initial: FeedbackItem[]) => {
	let rows = initial
	const threads = signalOf()
	const docs = signalOf()
	const threadOptions = vi.spyOn(threads.signal, 'options')
	const docOptions = vi.spyOn(docs.signal, 'options')

	const feedback = {
		list: vi.fn(async () => ok(rows as readonly FeedbackItem[])),
	} as unknown as FeedbackPort & { list: ReturnType<typeof vi.fn> }

	const container = {
		feedback,
		live: { feedback: { threads: threads.signal, docs: docs.signal } },
	} as unknown as Container
	const wrapper = ({ children }: { readonly children: React.ReactNode }) => (
		<ContainerProvider container={container}>{children}</ContainerProvider>
	)

	return {
		wrapper,
		list: feedback.list,
		threadOptions,
		docOptions,
		changeThreads: threads.change,
		changeDocs: docs.change,
		serve: (next: FeedbackItem[]) => {
			rows = next
		},
	}
}

const ids = (state: ReturnType<typeof useFeedback>) => (state.status === Status.Ready ? state.items.map(row => row.id) : [])

describe('useFeedback', () => {
	it('lists the project it is given, without dismissed items', async () => {
		const io = setup([item('a')])

		const { result } = renderHook(() => useFeedback(REF, false), { wrapper: io.wrapper })

		await waitFor(() => expect(ids(result.current)).toEqual(['a']))
		expect(io.list).toHaveBeenCalledWith(REF, { dismissed: false })
	})

	it('watches the threads and docs of the same project', async () => {
		const io = setup([])

		renderHook(() => useFeedback(REF, false), { wrapper: io.wrapper })

		await waitFor(() => expect(io.threadOptions).toHaveBeenCalledWith(REF))
		expect(io.docOptions).toHaveBeenCalledWith(REF)
	})

	it('reads again with dismissed items when the flag turns on', async () => {
		const io = setup([item('a')])

		const { result, rerender } = renderHook(({ dismissed }) => useFeedback(REF, dismissed), {
			initialProps: { dismissed: false },
			wrapper: io.wrapper,
		})
		await waitFor(() => expect(ids(result.current)).toEqual(['a']))

		io.serve([item('a'), item('gone')])
		rerender({ dismissed: true })

		await waitFor(() => expect(ids(result.current)).toEqual(['a', 'gone']))
		expect(io.list).toHaveBeenLastCalledWith(REF, { dismissed: true })
	})

	it.each([
		['thread', (io: ReturnType<typeof setup>) => io.changeThreads()],
		['doc', (io: ReturnType<typeof setup>) => io.changeDocs()],
	])('reads again when a %s changes', async (_, change) => {
		const io = setup([item('a')])

		const { result } = renderHook(() => useFeedback(REF, false), { wrapper: io.wrapper })
		await waitFor(() => expect(ids(result.current)).toEqual(['a']))

		io.serve([item('b'), item('a')])
		await change(io)

		await waitFor(() => expect(ids(result.current)).toEqual(['b', 'a']))
	})
})
