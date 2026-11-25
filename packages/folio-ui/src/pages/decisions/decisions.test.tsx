import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import {
	createMemoryHistory,
	createRootRoute,
	createRoute,
	createRouter,
	Outlet,
	RouterProvider,
} from '@tanstack/react-router'
import { ContainerProvider, type Container } from '@thom/folio-ui/app/container'
import { liveOf } from '@thom/folio-ui/test/live'
import { signalOf } from '@thom/folio-ui/test/signal'
import { DECISION_STATUS, type Decision } from '@thom/folio-domain/core/domain/decision'
import { domainId, ROLE, type Domain } from '@thom/folio-domain/core/domain/domain'
import { userId } from '@thom/folio-domain/core/domain/project'
import { authenticated } from '@thom/folio-domain/core/domain/session'
import { ok } from '@thom/folio-domain/lib/result'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { Decisions } from './index'
import { aDecision } from './test-records'

vi.mock('@journ/bloom/toast', () => ({ Toast: { show: { success: vi.fn(), error: vi.fn() } } }))

afterEach(cleanup)

const REF = 'acme/web/folio'

const domain: Domain = {
	id: domainId('dm1'),
	clientId: 'c1' as Domain['clientId'],
	slug: 'web',
	name: 'Web',
	descr: '',
	members: [
		{ userId: userId('u1'), role: ROLE.OWNER, email: 'ada@example.test', name: 'Ada Lovelace' },
		{ userId: userId('u2'), role: ROLE.EDITOR, email: 'bob@example.test', name: '' },
	],
	createdAt: new Date(0),
	updatedAt: new Date(0),
}

const decisions: readonly Decision[] = [
	aDecision(1, {
		status: DECISION_STATUS.SUPERSEDED,
		supersededBy: 'd3',
		content: { ...aDecision(1).content, title: 'Store ADRs as entries' },
	}),
	aDecision(2, { content: { ...aDecision(2).content, title: 'Who may accept a decision' } }),
	aDecision(3, {
		status: DECISION_STATUS.ACCEPTED,
		supersedes: 'd1',
		content: { ...aDecision(3).content, title: 'Store ADRs in a collection' },
	}),
]

const setup = (path: string, user = 'u1') => {
	const setStatus = vi.fn(async () => ok(decisions[1] as Decision))
	const session = authenticated({ id: userId(user), email: '', name: '', avatarUrl: undefined })
	const container = {
		connection: { onReconnect: () => () => {} },
		auth: {
			current: () => session,
			subscribe: () => () => {},
		},
		decisions: {
			list: vi.fn(async () => ok(decisions)),
			versions: vi.fn(async () =>
				ok([
					{
						version: 1,
						status: DECISION_STATUS.PROPOSED,
						content: decisions[1]!.content,
						author: userId('u1'),
						at: new Date('2026-11-20T10:00:00Z'),
					},
					{
						version: 2,
						status: DECISION_STATUS.PROPOSED,
						content: decisions[1]!.content,
						author: userId('u2'),
						at: new Date('2026-11-20T11:00:00Z'),
					},
				]),
			),
			setStatus,
			revise: vi.fn(),
		},
		domains: { get: async () => ok(domain) },
		issues: { list: async () => ok([]) },
		live: {
			decisions: signalOf().signal,
			domains: liveOf([domain]),
			issues: { issues: signalOf().signal, links: signalOf().signal },
		},
	} as unknown as Container

	const root = createRootRoute({ component: Outlet })
	const list = createRoute({
		getParentRoute: () => root,
		path: '/$client/$domain/$slug/decisions',
		component: Decisions,
	})
	const one = createRoute({
		getParentRoute: () => root,
		path: '/$client/$domain/$slug/decisions/$number',
		component: Decisions,
	})
	const router = createRouter({
		routeTree: root.addChildren([list, one]),
		history: createMemoryHistory({ initialEntries: [path] }),
	})

	render(
		<ContainerProvider container={container}>
			<RouterProvider router={router} />
		</ContainerProvider>,
	)
	return { router, setStatus }
}

const rows = () => screen.getAllByRole('row').slice(1)

describe('Decisions', () => {
	it('counts the decisions in the summary cards', async () => {
		setup('/acme/web/folio/decisions')

		const proposed = await screen.findByRole('button', { name: /Proposed/ })
		expect(within(proposed).getByText('1')).toBeTruthy()
		expect(within(screen.getByRole('button', { name: /Retired/ })).getByText('1')).toBeTruthy()
		expect(within(screen.getByRole('button', { name: /Rejected/ })).getByText('0')).toBeTruthy()
		expect(rows()).toHaveLength(3)
	})

	it('filters the table by a summary card and clears it on a second click', async () => {
		setup('/acme/web/folio/decisions')
		const user = userEvent.setup()

		await user.click(await screen.findByRole('button', { name: /In force/ }))
		expect(rows().map(row => row.textContent)).toEqual([expect.stringContaining('Store ADRs in a collection')])

		await user.click(screen.getByRole('button', { name: /In force/ }))
		expect(rows()).toHaveLength(3)
	})

	it('searches by title and by reference', async () => {
		setup('/acme/web/folio/decisions')
		const user = userEvent.setup()
		const search = await screen.findByPlaceholderText('Search decisions...')

		await user.type(search, 'accept{enter}')
		await waitFor(() => expect(rows()).toHaveLength(1))

		await user.clear(search)
		await user.type(search, 'ADR-0003{enter}')
		await waitFor(() => expect(rows().map(row => row.textContent)).toEqual([expect.stringContaining('ADR-0003')]))
	})

	it('opens a row in the sheet at its own address', async () => {
		const { router } = setup('/acme/web/folio/decisions')
		const user = userEvent.setup()

		await user.click(await screen.findByText('Who may accept a decision'))

		await waitFor(() => expect(router.state.location.pathname).toBe('/acme/web/folio/decisions/2'))
		expect(await screen.findByRole('heading', { name: 'Who may accept a decision' })).toBeTruthy()
	})

	it('keeps the list in reach while a decision is open', async () => {
		setup('/acme/web/folio/decisions/2')

		expect(await screen.findByRole('heading', { name: 'Who may accept a decision' })).toBeTruthy()
		expect(rows()).toHaveLength(3)
	})

	it('switches to another decision from the list without closing first', async () => {
		const { router } = setup('/acme/web/folio/decisions/2')
		const user = userEvent.setup()

		await screen.findByRole('heading', { name: 'Who may accept a decision' })
		await user.click(screen.getByText('Store ADRs in a collection'))

		await waitFor(() => expect(router.state.location.pathname).toBe('/acme/web/folio/decisions/3'))
		expect(await screen.findByRole('heading', { name: 'Store ADRs in a collection' })).toBeTruthy()
	})

	it('closes on Escape while focus stays in the list', async () => {
		const { router } = setup('/acme/web/folio/decisions/2')
		const user = userEvent.setup()

		await screen.findByRole('heading', { name: 'Who may accept a decision' })
		rows()[0]!.focus()
		await user.keyboard('{Escape}')

		await waitFor(() => expect(router.state.location.pathname).toBe('/acme/web/folio/decisions'))
	})

	it('shows the creator the status actions and Revise, with the activity', async () => {
		const { setStatus } = setup('/acme/web/folio/decisions/2')
		const user = userEvent.setup()

		const accept = await screen.findByRole('button', { name: 'Accept' })
		expect(screen.getByRole('button', { name: 'Reject' })).toBeTruthy()
		expect(screen.getByRole('button', { name: 'Revise' })).toBeTruthy()
		const activity = within(screen.getByText('Activity').closest('details') as HTMLElement)
		expect(activity.getAllByRole('listitem').map(item => item.textContent)).toEqual([
			expect.stringContaining('Proposed by Ada Lovelace'),
			expect.stringContaining('Revised by bob@example.test'),
		])

		await user.click(accept)
		expect(setStatus).toHaveBeenCalledWith(REF, 2, DECISION_STATUS.ACCEPTED)
	})

	it('asks before rejecting, then rejects', async () => {
		const { setStatus } = setup('/acme/web/folio/decisions/2')
		const user = userEvent.setup()

		await user.click(await screen.findByRole('button', { name: 'Reject' }))

		expect(screen.getByText('Reject ADR-0002? It cannot be undone.')).toBeTruthy()
		expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Keep' }))
		expect(setStatus).not.toHaveBeenCalled()

		await user.click(screen.getByRole('button', { name: 'Reject' }))
		expect(setStatus).toHaveBeenCalledWith(REF, 2, DECISION_STATUS.REJECTED)
	})

	it('keeps the decision on Keep', async () => {
		const { setStatus } = setup('/acme/web/folio/decisions/2')
		const user = userEvent.setup()

		await user.click(await screen.findByRole('button', { name: 'Reject' }))
		await user.click(screen.getByRole('button', { name: 'Keep' }))

		expect(screen.getByRole('button', { name: 'Accept' })).toBeTruthy()
		expect(setStatus).not.toHaveBeenCalled()
	})

	it('shows another member only Revise', async () => {
		setup('/acme/web/folio/decisions/2', 'u2')

		expect(await screen.findByRole('button', { name: 'Revise' })).toBeTruthy()
		expect(screen.queryByRole('button', { name: 'Accept' })).toBeNull()
		expect(screen.queryByRole('button', { name: 'Reject' })).toBeNull()
	})

	it('links a superseded decision to its replacement and offers no action', async () => {
		setup('/acme/web/folio/decisions/1')

		const link = await screen.findByRole('link', { name: 'ADR-0003' })
		expect(link.getAttribute('href')).toBe('/acme/web/folio/decisions/3')
		expect(screen.queryByRole('button', { name: 'Revise' })).toBeNull()
		expect(screen.queryByRole('button', { name: 'Accept' })).toBeNull()
	})

	it('opens the revise form inside the sheet', async () => {
		setup('/acme/web/folio/decisions/2')
		const user = userEvent.setup()

		await user.click(await screen.findByRole('button', { name: 'Revise' }))

		expect(await screen.findByRole('button', { name: 'Save as version 2' })).toBeTruthy()
		await user.click(screen.getByRole('button', { name: 'Cancel' }))
		expect(await screen.findByRole('button', { name: 'Accept' })).toBeTruthy()
	})
})
