import { act, renderHook, waitFor } from '@testing-library/react'
import type { NeedsYouItem, ReadMarks } from '@thom/folio-domain/core/domain/needs-you'
import type { BadgePort, ReadMarksPort } from '@thom/folio-domain/core/ports/needs-you'
import { Status } from '@thom/folio-domain/lib/async-status'
import { err, ok } from '@thom/folio-domain/lib/result'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { type Container, ContainerProvider } from './container'
import { NeedsYouProvider, useNeedsYouFeed } from './needs-you-feed'

const toast = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }))
vi.mock('@journ/bloom/toast', () => ({ Toast: { show: toast } }))

const { first, second } = vi.hoisted(() => {
	const item = (key: string, at: string): NeedsYouItem => ({
		kind: 'run',
		key,
		run: key,
		where: 'thom/folio',
		title: key,
		preview: '',
		at: new Date(at),
	})
	return { first: item('run:r1', '2026-12-01T10:00:00Z'), second: item('run:r2', '2026-12-01T11:00:00Z') }
})

vi.mock('./use-needs-you', () => ({ useNeedsYou: () => ({ status: 'ready', items: [first, second] }) }))

afterEach(() => {
	vi.clearAllMocks()
})

const setup = (ports: { readonly readMarks?: ReadMarksPort; readonly badge?: BadgePort }) => {
	const container = { ...ports } as unknown as Container
	const wrapper = ({ children }: { readonly children: React.ReactNode }) => (
		<ContainerProvider container={container}>
			<NeedsYouProvider>{children}</NeedsYouProvider>
		</ContainerProvider>
	)
	return renderHook(() => useNeedsYouFeed(), { wrapper })
}

const marksOf = (initial: ReadMarks) => ({
	load: vi.fn(async () => ok(initial)),
	save: vi.fn(async (_marks: ReadMarks) => ok(undefined)),
})

const badgeOf = () => ({ show: vi.fn(async (_count: number) => ok(undefined)) })

describe('NeedsYouProvider', () => {
	it('shows the unread count on the badge once the marks load', async () => {
		const badge = badgeOf()

		setup({ readMarks: marksOf({ 'run:r1': '2026-12-01T10:00:00.000Z' }), badge })

		await waitFor(() => expect(badge.show).toHaveBeenCalledWith(1))
		expect(badge.show).toHaveBeenCalledTimes(1)
	})

	it('marks an opened item read, saves the marks and lowers the badge', async () => {
		const readMarks = marksOf({})
		const badge = badgeOf()
		const { result } = setup({ readMarks, badge })
		await waitFor(() => expect(badge.show).toHaveBeenCalledWith(2))

		act(() => result.current?.open(second))

		expect(result.current?.isUnread(second)).toBe(false)
		expect(result.current?.isUnread(first)).toBe(true)
		expect(readMarks.save).toHaveBeenCalledWith({ 'run:r2': '2026-12-01T11:00:00.000Z' })
		await waitFor(() => expect(badge.show).toHaveBeenLastCalledWith(1))
	})

	it('waits for the marks before it shows the feed', async () => {
		const readMarks = { load: () => new Promise<never>(() => {}), save: vi.fn() }

		const { result } = setup({ readMarks })

		expect(result.current?.state).toEqual({ status: Status.Loading })
	})

	it('counts every item unread when the marks fail to load, and says so', async () => {
		const badge = badgeOf()

		setup({ readMarks: { load: async () => err(new Error('disk full')), save: vi.fn() }, badge })

		await waitFor(() => expect(badge.show).toHaveBeenCalledWith(2))
		expect(toast.error).toHaveBeenCalledWith('Failed to load the read items: disk full')
	})

	it('says when the badge fails', async () => {
		setup({ readMarks: marksOf({}), badge: { show: async () => err(new Error('no dock')) } })

		await waitFor(() => expect(toast.error).toHaveBeenCalledWith('Failed to update the Dock badge: no dock'))
	})

	it('keeps the marks in memory without a store', async () => {
		const { result } = setup({})

		expect(result.current?.state).toEqual({ status: Status.Ready, items: [first, second] })
		act(() => result.current?.open(first))

		expect(result.current?.isUnread(first)).toBe(false)
	})
})
