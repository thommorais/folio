import { renderHook, waitFor } from '@testing-library/react'
import { PLAN_STATUS } from '_/core/domain/plan'
import type { Live } from '_/core/ports/live'
import { Status } from '_/lib/async-status'
import { liveOf } from '_/test/live'
import { aPlan } from '_/test/records'
import { describe, expect, it, vi } from 'vitest'
import { type Container, ContainerProvider } from './container'
import { useDomains } from './use-domains'
import { usePlans } from './use-plans'
import { useProjects } from './use-projects'

vi.mock('_/routing/use-scope', () => ({ useScope: () => ({ client: 'acme', domain: 'web' }) }))

const wrapperOf = (live: object) => {
	const container = { live } as unknown as Container

	return ({ children }: { readonly children: React.ReactNode }) => (
		<ContainerProvider container={container}>{children}</ContainerProvider>
	)
}

const spied = <TEntity extends Record<'id', unknown>, TQuery>(rows: readonly TEntity[]) => {
	const live = liveOf<TEntity, TQuery>(rows)
	const options = vi.fn(live.options)

	return { live: { ...live, options } as Live<TEntity, TQuery>, options }
}

describe('useProjects', () => {
	it('hands the filter to the source options and lists what it reads', async () => {
		const { live, options } = spied([{ id: 'p1', slug: 'folio' }])

		const { result } = renderHook(() => useProjects({ search: 'fo' }), { wrapper: wrapperOf({ projects: live }) })

		await waitFor(() => expect(result.current.status).toBe(Status.Ready))
		expect(options).toHaveBeenCalledWith({ search: 'fo' })
	})

	it('reads nothing while skipped', async () => {
		const { live } = spied([{ id: 'p1' }])

		const { result } = renderHook(() => useProjects({}, true), { wrapper: wrapperOf({ projects: live }) })

		await new Promise(resolve => setTimeout(resolve, 20))
		expect(result.current.status).toBe(Status.Loading)
	})
})

describe('useDomains', () => {
	it('hands the filter to the source options', async () => {
		const { live, options } = spied([{ id: 'd1' }])

		const { result } = renderHook(() => useDomains({ clientId: 'c1' as never }), {
			wrapper: wrapperOf({ domains: live }),
		})

		await waitFor(() => expect(result.current.status).toBe(Status.Ready))
		expect(options).toHaveBeenCalledWith({ clientId: 'c1' })
	})
})

describe('usePlans', () => {
	it('scopes the read to the project by client, domain and slug', async () => {
		const { live, options } = spied([aPlan('a')])

		const { result } = renderHook(() => usePlans('folio', { ticketId: 't1' }), { wrapper: wrapperOf({ plans: live }) })

		await waitFor(() => expect(result.current.status).toBe(Status.Ready))
		expect(options).toHaveBeenCalledWith({ project: 'acme/web/folio', filter: { ticketId: 't1' } })
	})

	it('orders plans by status rank, which the server cannot do', async () => {
		const { live } = spied([
			aPlan('done', { status: PLAN_STATUS.DONE }),
			aPlan('active', { status: PLAN_STATUS.ACTIVE }),
			aPlan('draft', { status: PLAN_STATUS.DRAFT }),
		])

		const { result } = renderHook(() => usePlans('folio', { sort: { field: 'status', direction: 'asc' } }), {
			wrapper: wrapperOf({ plans: live }),
		})

		await waitFor(() => expect(result.current.status).toBe(Status.Ready))
		expect(result.current.status === Status.Ready && result.current.plans.map(plan => plan.id)).toEqual([
			'active',
			'draft',
			'done',
		])
	})
})
