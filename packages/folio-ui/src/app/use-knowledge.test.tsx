import { renderHook, waitFor } from '@testing-library/react'
import type { ConnectionPort } from '@thom/folio-domain/core/ports/connection'
import type { Knowledge, KnowledgePort } from '@thom/folio-domain/core/ports/knowledge'
import { Status } from '@thom/folio-domain/lib/async-status'
import { ok } from '@thom/folio-domain/lib/result'
import { describe, expect, it, vi } from 'vitest'
import { signalOf } from '@thom/folio-ui/test/signal'
import { watchedOf } from '@thom/folio-ui/test/watched'
import { ContainerProvider, type Container } from './container'
import { useKnowledge, useKnowledgeList } from './use-knowledge'

const note = (id: string, title = id): Knowledge => ({
	id,
	slug: id,
	title,
	body: '',
	projectId: '',
	tags: [],
	createdAt: new Date(0),
	updatedAt: new Date(0),
})

const fakeConnection = () => {
	const listeners = new Set<() => void>()

	return {
		port: {
			onReconnect: (listener: () => void) => {
				listeners.add(listener)
				return () => listeners.delete(listener)
			},
			retry: () => {},
			onStatusChange: () => () => {},
		} satisfies ConnectionPort,
		reconnect: () => {
			for (const listener of listeners) listener()
		},
	}
}

const fakePort = (initial: Knowledge[]) => {
	let rows = initial

	const port = {
		list: vi.fn(async () => ok(rows as readonly Knowledge[])),
		get: vi.fn(async (ref: string) => ok(rows.find(row => row.id === ref || row.slug === ref) ?? note(ref))),
	} satisfies KnowledgePort

	return {
		port,
		setServer: (next: Knowledge[]) => {
			rows = next
		},
	}
}

const wrapperFor = (
	knowledge: KnowledgePort,
	connection: ConnectionPort,
	signal = signalOf().signal,
	record = watchedOf<Knowledge>([]).live,
) => {
	const container = { knowledge, connection, live: { knowledge: { list: signal, record } } } as unknown as Container

	return ({ children }: { readonly children: React.ReactNode }) => (
		<ContainerProvider container={container}>{children}</ContainerProvider>
	)
}

describe('useKnowledgeList', () => {
	it('reads the list again when any note changes', async () => {
		const io = fakePort([note('a')])
		const connection = fakeConnection()
		const changes = signalOf()

		const { result } = renderHook(() => useKnowledgeList('term'), {
			wrapper: wrapperFor(io.port, connection.port, changes.signal),
		})
		await waitFor(() => expect(result.current).toEqual({ status: Status.Ready, notes: [note('a')] }))

		io.setServer([note('a'), note('b')])
		await changes.change()

		await waitFor(() => expect(result.current).toEqual({ status: Status.Ready, notes: [note('a'), note('b')] }))
		expect(io.port.list).toHaveBeenLastCalledWith({ text: 'term' })
	})

	it('reads the list again on reconnect', async () => {
		const io = fakePort([note('a')])
		const connection = fakeConnection()
		const changes = signalOf()

		const { result } = renderHook(() => useKnowledgeList(''), {
			wrapper: wrapperFor(io.port, connection.port, changes.signal),
		})
		await waitFor(() => expect(result.current.status).toBe(Status.Ready))

		io.setServer([note('b')])
		await changes.reconnect()

		await waitFor(() => expect(result.current).toEqual({ status: Status.Ready, notes: [note('b')] }))
	})

	it('reads again when the search text changes', async () => {
		const io = fakePort([note('a')])
		const connection = fakeConnection()

		const { result, rerender } = renderHook(({ text }) => useKnowledgeList(text), {
			initialProps: { text: '' },
			wrapper: wrapperFor(io.port, connection.port),
		})
		await waitFor(() => expect(result.current.status).toBe(Status.Ready))

		rerender({ text: 'tip' })

		await waitFor(() => expect(io.port.list).toHaveBeenLastCalledWith({ text: 'tip' }))
		await waitFor(() => expect(result.current.status).toBe(Status.Ready))
	})

	it('stops watching on unmount', async () => {
		const io = fakePort([])
		const connection = fakeConnection()
		const changes = signalOf()

		const { unmount } = renderHook(() => useKnowledgeList(''), {
			wrapper: wrapperFor(io.port, connection.port, changes.signal),
		})
		await waitFor(() => expect(changes.subscribed()).toBe(1))

		unmount()

		await waitFor(() => expect(changes.subscribed()).toBe(0))
	})
})

describe('useKnowledge', () => {
	it('swaps in an update to the note', async () => {
		const io = fakePort([note('a', 'Old')])
		const connection = fakeConnection()
		const watched = watchedOf([note('a', 'Old')])

		const { result } = renderHook(() => useKnowledge('a'), {
			wrapper: wrapperFor(io.port, connection.port, undefined, watched.live),
		})
		await waitFor(() => expect(result.current).toEqual({ status: Status.Ready, note: note('a', 'Old') }))

		watched.serve([note('a', 'New')])
		await watched.change()

		await waitFor(() => expect(result.current).toEqual({ status: Status.Ready, note: note('a', 'New') }))
	})

	it('goes to gone when the note is deleted', async () => {
		const io = fakePort([note('a', 'Tip')])
		const connection = fakeConnection()
		const watched = watchedOf([note('a', 'Tip')])

		const { result } = renderHook(() => useKnowledge('a'), {
			wrapper: wrapperFor(io.port, connection.port, undefined, watched.live),
		})
		await waitFor(() => expect(result.current.status).toBe(Status.Ready))

		watched.serve([])
		await watched.change()

		await waitFor(() => expect(result.current).toEqual({ status: Status.Gone, title: 'Tip' }))
	})
})
