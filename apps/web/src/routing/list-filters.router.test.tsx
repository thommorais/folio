import { act, cleanup, render, waitFor } from '@testing-library/react'
import {
	createBrowserHistory,
	createRootRoute,
	createRoute,
	createRouter,
	Outlet,
	RouterProvider,
} from '@tanstack/react-router'
import { NuqsAdapter } from 'nuqs/adapters/tanstack-router'
import { afterEach, describe, expect, it } from 'vitest'
import { ticketsFilters, useListFilters } from './list-filters'
import { stringifySearch } from './stringify-search'

afterEach(cleanup)

const mount = (url: string) => {
	window.history.replaceState({}, '', url)
	let current: ReturnType<typeof useListFilters<typeof ticketsFilters>> | undefined
	const Probe = () => {
		current = useListFilters(ticketsFilters)
		return null
	}

	const root = createRootRoute({
		component: () => (
			<NuqsAdapter>
				<Outlet />
			</NuqsAdapter>
		),
	})
	const page = createRoute({ getParentRoute: () => root, path: '/tickets', component: Probe })
	const router = createRouter({
		routeTree: root.addChildren([page]),
		stringifySearch,
		history: createBrowserHistory(),
	})
	render(<RouterProvider router={router} />)

	return { router, filters: () => current }
}

const params = (router: { state: { location: { href: string } } }) =>
	new URLSearchParams(router.state.location.href.split('?')[1] ?? '')

describe('useListFilters under the router', () => {
	it('reads filters the router parsed as json', async () => {
		const { filters } = mount('/tickets?statuses=open,done&q=123&tags=true&sort=title,asc')

		await waitFor(() => expect(filters()).toBeDefined())
		expect(filters()?.[0]).toEqual({
			statuses: ['open', 'done'],
			q: '123',
			tags: ['true'],
			sort: { field: 'title', direction: 'asc' },
		})
	})

	it('writes filters back to the url and keeps the others', async () => {
		const { router, filters } = mount('/tickets?q=nav')

		await waitFor(() => expect(filters()).toBeDefined())
		act(() => filters()?.[1]({ statuses: ['done', 'open'], priority: 'high' }))

		await waitFor(() => expect(params(router).get('statuses')).toBe('done,open'))
		expect(params(router).get('priority')).toBe('high')
		expect(params(router).get('q')).toBe('nav')
		expect(router.state.location.href).toContain('statuses=done,open')
	})

	it('removes a cleared filter from the url', async () => {
		const { router, filters } = mount('/tickets?q=nav&tags=web')

		await waitFor(() => expect(filters()).toBeDefined())
		act(() => filters()?.[1]({ tags: undefined }))

		await waitFor(() => expect(params(router).has('tags')).toBe(false))
		expect(params(router).get('q')).toBe('nav')
	})
})
