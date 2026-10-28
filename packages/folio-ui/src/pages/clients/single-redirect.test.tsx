import { cleanup, render, screen } from '@testing-library/react'
import {
	createMemoryHistory,
	createRootRoute,
	createRoute,
	createRouter,
	Outlet,
	RouterProvider,
} from '@tanstack/react-router'
import { ContainerProvider, type Container } from '@thom/folio-ui/app/container'
import { clientId, type Client } from '@thom/folio-domain/core/domain/client'
import { domainId, type Domain } from '@thom/folio-domain/core/domain/domain'
import { projectId, type Project } from '@thom/folio-domain/core/domain/project'
import { ok } from '@thom/folio-domain/lib/result'
import { liveOf } from '@thom/folio-ui/test/live'
import { Route as ClientRoute } from '@thom/folio-ui/routes/_authenticated/$client/index'
import { Route as DomainRoute } from '@thom/folio-ui/routes/_authenticated/$client/$domain/index'
import { afterEach, describe, expect, it, vi } from 'vitest'

vi.mock('@thom/folio-ui/components/motion/stagger', () => ({
	StaggerItem: ({ children }: { readonly children: React.ReactNode }) => <>{children}</>,
}))

afterEach(cleanup)

const at = new Date('2026-01-01')

const acme: Client = {
	id: clientId('c1'),
	slug: 'acme',
	name: 'Acme',
	site: '',
	logo: '',
	descr: '',
	createdAt: at,
	updatedAt: at,
}

const aDomain = (slug: string): Domain => ({
	id: domainId(`d-${slug}`),
	clientId: acme.id,
	slug,
	name: `Domain ${slug}`,
	descr: '',
	members: [],
	createdAt: at,
	updatedAt: at,
})

const aProject = (slug: string, domain: Domain): Project => ({
	id: projectId(`p-${slug}`),
	domainId: domain.id,
	slug,
	name: `Project ${slug}`,
	descr: '',
	archived: false,
	createdAt: at,
	updatedAt: at,
})

const containerOf = (
	domains: readonly Domain[],
	projects: readonly Project[],
	getDomain = async (_client: string, slug: string) => ok(domains.find(domain => domain.slug === slug) as Domain),
): Container =>
	({
		connection: { onReconnect: () => () => {} },
		clients: { get: async () => ok(acme) },
		domains: {
			get: getDomain,
			list: async () => ok(domains),
		},
		projects: { list: async () => ok(projects) },
		live: { clients: liveOf([acme]), domains: liveOf(domains), projects: liveOf(projects) },
	}) as unknown as Container

const renderAt = (
	path: string,
	domains: readonly Domain[],
	projects: readonly Project[],
	getDomain?: Parameters<typeof containerOf>[2],
) => {
	const mounted = vi.fn<(page: string) => void>()
	const ClientPage = ClientRoute.options.component as React.ComponentType
	const DomainPage = DomainRoute.options.component as React.ComponentType
	const root = createRootRoute({ component: Outlet })
	const layout = createRoute({ getParentRoute: () => root, id: '_authenticated' })
	const client = createRoute({ getParentRoute: () => layout, path: '$client' })
	const clientIndex = createRoute({
		getParentRoute: () => client,
		path: '/',
		beforeLoad: ClientRoute.options.beforeLoad as never,
		component: () => {
			mounted('client')
			return <ClientPage />
		},
	})
	const domain = createRoute({ getParentRoute: () => client, path: '$domain' })
	const domainIndex = createRoute({
		getParentRoute: () => domain,
		path: '/',
		beforeLoad: DomainRoute.options.beforeLoad as never,
		component: () => {
			mounted('domain')
			return <DomainPage />
		},
	})
	const project = createRoute({
		getParentRoute: () => domain,
		path: '$slug',
		component: () => <p>project page</p>,
	})
	const container = containerOf(domains, projects, getDomain)
	const router = createRouter({
		context: { container },
		routeTree: root.addChildren([layout.addChildren([client.addChildren([clientIndex, domain.addChildren([domainIndex, project])])])]),
		history: createMemoryHistory({ initialEntries: [path] }),
	})

	render(
		<ContainerProvider container={container}>
			<RouterProvider router={router} />
		</ContainerProvider>,
	)

	return { router, mounted }
}

describe('a client with one domain', () => {
	it('skips the domain list and opens the domain', async () => {
		const web = aDomain('web')
		const { router } = renderAt('/acme', [web], [aProject('api', web), aProject('site', web)])

		expect(await screen.findByText('Project api')).toBeDefined()
		expect(router.state.location.pathname).toBe('/acme/web')
	})

	it('never paints the domain list on the way', async () => {
		const web = aDomain('web')
		const { mounted } = renderAt('/acme', [web], [aProject('api', web), aProject('site', web)])

		await screen.findByText('Project api')
		expect(mounted).not.toHaveBeenCalledWith('client')
	})

	it('lists the domains when there are two', async () => {
		const { router } = renderAt('/acme', [aDomain('web'), aDomain('infra')], [])

		expect(await screen.findByText('Domain web')).toBeDefined()
		expect(screen.getByText('Domain infra')).toBeDefined()
		expect(router.state.location.pathname).toBe('/acme')
	})

	it('says so when it has no domains', async () => {
		renderAt('/acme', [], [])

		expect(await screen.findByText('No domains in this client yet.')).toBeDefined()
	})
})

describe('a domain with one project', () => {
	it('skips the project list and opens the project', async () => {
		const web = aDomain('web')
		const { router } = renderAt('/acme/web', [web], [aProject('api', web)])

		expect(await screen.findByText('project page')).toBeDefined()
		expect(router.state.location.pathname).toBe('/acme/web/api')
	})

	it('goes through the domain to the project from the client', async () => {
		const web = aDomain('web')
		const { mounted } = renderAt('/acme', [web], [aProject('api', web)])

		expect(await screen.findByText('project page')).toBeDefined()
		expect(mounted).not.toHaveBeenCalled()
	})

	it('opens the project from the client without loading the domain route', async () => {
		const web = aDomain('web')
		const getDomain = vi.fn(async () => ok(web))
		const { router } = renderAt('/acme', [web], [aProject('api', web)], getDomain)

		expect(await screen.findByText('project page')).toBeDefined()
		expect(router.state.location.pathname).toBe('/acme/web/api')
		expect(getDomain).not.toHaveBeenCalled()
	})

	it('lists the projects when there are two', async () => {
		const web = aDomain('web')
		renderAt('/acme/web', [web], [aProject('api', web), aProject('site', web)])

		expect(await screen.findByText('Project api')).toBeDefined()
		expect(screen.getByText('Project site')).toBeDefined()
		expect(screen.queryByText('project page')).toBeNull()
	})

	it('says so when it has no projects', async () => {
		renderAt('/acme/web', [aDomain('web')], [])

		expect(await screen.findByText('No projects in this domain yet.')).toBeDefined()
	})
})
