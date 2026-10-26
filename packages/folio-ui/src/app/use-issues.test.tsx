import { renderHook, waitFor } from '@testing-library/react'
import type { Issue } from '@thom/folio-domain/core/domain/issue'
import type { IssuesPort } from '@thom/folio-domain/core/ports/issues'
import { Status } from '@thom/folio-domain/lib/async-status'
import { ok } from '@thom/folio-domain/lib/result'
import { signalOf } from '@thom/folio-ui/test/signal'
import { anIssue } from '@thom/folio-domain/test/records'
import { describe, expect, it, vi } from 'vitest'
import { type Container, ContainerProvider } from './container'
import { useIssues } from './use-issues'

const REF = 'acme/web/p1'

const setup = (initial: Issue[]) => {
	let rows = initial
	const listed: string[] = []
	const changes = signalOf<{ project: string }>()
	const links = signalOf()
	const options = vi.spyOn(changes.signal, 'options')
	const linkOptions = vi.spyOn(links.signal, 'options')

	const issues = {
		list: async (project: string) => {
			listed.push(project)
			return ok(rows as readonly Issue[])
		},
	} as unknown as IssuesPort

	const container = {
		issues,
		live: { issues: { issues: changes.signal, links: links.signal } },
	} as unknown as Container
	const wrapper = ({ children }: { readonly children: React.ReactNode }) => (
		<ContainerProvider container={container}>{children}</ContainerProvider>
	)

	return {
		wrapper,
		listed,
		options,
		linkOptions,
		changeIssues: changes.change,
		changeLinks: links.change,
		serve: (next: Issue[]) => {
			rows = next
		},
	}
}

const ids = (state: ReturnType<typeof useIssues>) => (state.status === Status.Ready ? state.issues.map(row => row.id) : [])

describe('useIssues', () => {
	it('reads the project it is given', async () => {
		const io = setup([anIssue('a')])

		const { result } = renderHook(() => useIssues(REF), { wrapper: io.wrapper })

		await waitFor(() => expect(ids(result.current)).toEqual(['a']))
		expect([...new Set(io.listed)]).toEqual([REF])
	})

	it('watches the same project and filter it lists', async () => {
		const io = setup([])

		renderHook(() => useIssues(REF, { archived: true }), { wrapper: io.wrapper })

		await waitFor(() =>
			expect(io.options).toHaveBeenCalledWith({ project: 'acme/web/p1', filter: { archived: true } }),
		)
	})

	it('watches the links of the project it lists, not every link', async () => {
		const io = setup([])

		renderHook(() => useIssues(REF), { wrapper: io.wrapper })

		await waitFor(() => expect(io.linkOptions).toHaveBeenCalledWith({ project: REF }))
	})

	it('reads nothing while skipped, then reads once it stops being skipped', async () => {
		const io = setup([anIssue('a')])

		const { result, rerender } = renderHook(({ skip }) => useIssues(REF, undefined, { skip }), {
			initialProps: { skip: true },
			wrapper: io.wrapper,
		})
		await new Promise(resolve => setTimeout(resolve, 50))

		expect(io.listed).toEqual([])
		expect(result.current.status).toBe(Status.Loading)

		rerender({ skip: false })

		await waitFor(() => expect(ids(result.current)).toEqual(['a']))
	})

	it('orders priority by rank, not by the stored text', async () => {
		const io = setup([anIssue('m', { priority: 'medium' }), anIssue('h', { priority: 'high' }), anIssue('l', { priority: 'low' })])

		const { result } = renderHook(() => useIssues(REF, { sort: { field: 'priority', direction: 'desc' } }), {
			wrapper: io.wrapper,
		})

		await waitFor(() => expect(ids(result.current)).toEqual(['h', 'm', 'l']))
	})

	it('reads again when an issue changes and places it where the sort puts it', async () => {
		const io = setup([anIssue('old', { createdAt: new Date(2026, 0, 1) })])

		const { result } = renderHook(() => useIssues(REF), { wrapper: io.wrapper })
		await waitFor(() => expect(ids(result.current)).toEqual(['old']))

		io.serve([anIssue('old', { createdAt: new Date(2026, 0, 1) }), anIssue('new', { createdAt: new Date(2026, 0, 2) })])
		await io.changeIssues()

		await waitFor(() => expect(ids(result.current)).toEqual(['new', 'old']))
	})

	it('reads again when a link changes, since a link touches no issue record', async () => {
		const io = setup([anIssue('a'), anIssue('b')])

		const { result } = renderHook(() => useIssues(REF), { wrapper: io.wrapper })
		await waitFor(() => expect(ids(result.current)).toEqual(['a', 'b']))

		io.serve([anIssue('a', { parentId: undefined }), anIssue('b'), anIssue('c')])
		await io.changeLinks()

		await waitFor(() => expect(ids(result.current)).toHaveLength(3))
	})

	it('does not drop back to loading while it reads again', async () => {
		const io = setup([anIssue('a')])

		const { result } = renderHook(() => useIssues(REF), { wrapper: io.wrapper })
		await waitFor(() => expect(ids(result.current)).toEqual(['a']))

		await io.changeIssues()

		expect(result.current.status).toBe(Status.Ready)
	})

	it('reads once per change, however many times the live view is rebuilt', async () => {
		const io = setup([anIssue('a')])

		const { result } = renderHook(() => useIssues(REF), { wrapper: io.wrapper })
		await waitFor(() => expect(ids(result.current)).toEqual(['a']))
		await new Promise(resolve => setTimeout(resolve, 50))

		const before = io.listed.length
		await io.changeIssues()
		await new Promise(resolve => setTimeout(resolve, 50))

		expect(io.listed.length - before).toBe(1)
	})
})
