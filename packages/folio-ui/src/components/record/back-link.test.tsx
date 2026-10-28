import { cleanup, fireEvent, render, screen } from '@testing-library/react'
import {
	createMemoryHistory,
	createRootRoute,
	createRoute,
	createRouter,
	Link,
	Outlet,
	RouterProvider,
} from '@tanstack/react-router'
import { afterEach, describe, expect, it } from 'vitest'
import { BackLink } from './back-link'

afterEach(cleanup)

const renderAt = (path: string) => {
	const root = createRootRoute({ component: Outlet })
	const ticket = createRoute({
		getParentRoute: () => root,
		path: 'ticket',
		component: () => (
			<>
				<p>Ticket view</p>
				<Link to='/notes/$note' params={{ note: 'a' }}>
					Open note
				</Link>
			</>
		),
	})
	const list = createRoute({ getParentRoute: () => root, path: 'notes', component: () => <p>Notes list</p> })
	const note = createRoute({
		getParentRoute: () => root,
		path: 'notes/$note',
		component: () => <BackLink to='/notes' label='Notes' />,
	})
	const router = createRouter({
		routeTree: root.addChildren([ticket, list, note]),
		history: createMemoryHistory({ initialEntries: [path] }),
	})

	return render(<RouterProvider router={router} />)
}

describe('BackLink', () => {
	it('returns to the previous view when there is one', async () => {
		renderAt('/ticket')
		fireEvent.click(await screen.findByText('Open note'))

		fireEvent.click(await screen.findByText('← Back'))

		expect(await screen.findByText('Ticket view')).toBeTruthy()
	})

	it('goes to the fallback when the view was opened directly', async () => {
		renderAt('/notes/a')

		fireEvent.click(await screen.findByText('← Notes'))

		expect(await screen.findByText('Notes list')).toBeTruthy()
	})
})
