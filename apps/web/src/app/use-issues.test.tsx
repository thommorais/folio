import { renderHook, waitFor } from '@testing-library/react'
import type { Issue } from '_/core/domain/issue'
import type { IssuesPort } from '_/core/ports/issues'
import { Status } from '_/lib/async-status'
import { ok } from '_/lib/result'
import { signalOf } from '_/test/signal'
import { anIssue } from '_/test/records'
import { describe, expect, it, vi } from 'vitest'
import { type Container, ContainerProvider } from './container'
import { useIssues } from './use-issues'

vi.mock('_/routing/use-scope', () => ({ useScope: () => ({ client: 'acme', domain: 'web' }) }))

const setup = (initial: Issue[]) => {
	let rows = initial
	const listed: string[] = []
	const changes = signalOf<{ project: string }>()
	const links = signalOf()
	const options = vi.spyOn(changes.signal, 'options')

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
		changeIssues: changes.change,
		changeLinks: links.change,
		serve: (next: Issue[]) => {
			rows = next
		},
	}
}

const ids = (state: ReturnType<typeof useIssues>) => (state.status === Status.Ready ? state.issues.map(row => row.id) : [])

describe('useIssues', () => {
	it('reads the project by client, domain and slug, since a slug repeats across domains', async () => {
		const io = setup([anIssue('a')])

		const { result } = renderHook(() => useIssues('p1'), { wrapper: io.wrapper })

		await waitFor(() => expect(ids(result.current)).toEqual(['a']))
		expect([...new Set(io.listed)]).toEqual(['acme/web/p1'])
	})

	it('watches the same project and filter it lists', async () => {
		const io = setup([])

		renderHook(() => useIssues('p1', { archived: true }), { wrapper: io.wrapper })

		await waitFor(() =>
			expect(io.options).toHaveBeenCalledWith({ project: 'acme/web/p1', filter: { archived: true } }),
		)
	})

	it('orders priority by rank, not by the stored text', async () => {
		const io = setup([anIssue('m', { priority: 'medium' }), anIssue('h', { priority: 'high' }), anIssue('l', { priority: 'low' })])

		const { result } = renderHook(() => useIssues('p1', { sort: { field: 'priority', direction: 'desc' } }), {
			wrapper: io.wrapper,
		})

		await waitFor(() => expect(ids(result.current)).toEqual(['h', 'm', 'l']))
	})

	it('reads again when an issue changes and places it where the sort puts it', async () => {
		const io = setup([anIssue('old', { createdAt: new Date(2026, 0, 1) })])

		const { result } = renderHook(() => useIssues('p1'), { wrapper: io.wrapper })
		await waitFor(() => expect(ids(result.current)).toEqual(['old']))

		io.serve([anIssue('old', { createdAt: new Date(2026, 0, 1) }), anIssue('new', { createdAt: new Date(2026, 0, 2) })])
		await io.changeIssues()

		await waitFor(() => expect(ids(result.current)).toEqual(['new', 'old']))
	})

	it('reads again when a link changes, since a link touches no issue record', async () => {
		const io = setup([anIssue('a'), anIssue('b')])

		const { result } = renderHook(() => useIssues('p1'), { wrapper: io.wrapper })
		await waitFor(() => expect(ids(result.current)).toEqual(['a', 'b']))

		io.serve([anIssue('a', { parentId: undefined }), anIssue('b'), anIssue('c')])
		await io.changeLinks()

		await waitFor(() => expect(ids(result.current)).toHaveLength(3))
	})

	it('does not drop back to loading while it reads again', async () => {
		const io = setup([anIssue('a')])

		const { result } = renderHook(() => useIssues('p1'), { wrapper: io.wrapper })
		await waitFor(() => expect(ids(result.current)).toEqual(['a']))

		await io.changeIssues()

		expect(result.current.status).toBe(Status.Ready)
	})
})
