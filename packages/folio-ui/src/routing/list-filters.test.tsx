import { act, renderHook } from '@testing-library/react'
import { NuqsTestingAdapter, type OnUrlUpdateFunction } from 'nuqs/adapters/testing'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createListMemory } from '@thom/folio-ui/adapters/browser/list-memory'
import { LIST, restoreFilters, rememberFilters, useListFilters, ticketsFilters } from './list-filters'

const wrap = (searchParams: string, onUrlUpdate?: OnUrlUpdateFunction) => {
	const Wrapper = ({ children }: { children: React.ReactNode }) => (
		<NuqsTestingAdapter searchParams={searchParams} onUrlUpdate={onUrlUpdate}>
			{children}
		</NuqsTestingAdapter>
	)
	return Wrapper
}

describe('useListFilters', () => {
	it('reads every filter from the url', () => {
		const { result } = renderHook(() => useListFilters(ticketsFilters), {
			wrapper: wrap('?statuses=open,done&priority=high&tags=web&q=nav&archived=true&sort=title,asc'),
		})

		expect(result.current[0]).toEqual({
			statuses: ['open', 'done'],
			priority: 'high',
			tags: ['web'],
			q: 'nav',
			archived: true,
			sort: { field: 'title', direction: 'asc' },
		})
	})

	it('reports an absent filter as undefined, not null', () => {
		const { result } = renderHook(() => useListFilters(ticketsFilters), { wrapper: wrap('') })

		expect(result.current[0]).toEqual({})
		expect(result.current[0].q).toBeUndefined()
	})

	it('drops values outside the allowed set and an empty list', () => {
		const { result } = renderHook(() => useListFilters(ticketsFilters), {
			wrapper: wrap('?statuses=bogus&priority=nope&sort=bogus,asc&tags='),
		})

		expect(result.current[0]).toEqual({})
	})

	it('writes a patch to the url and clears a filter set to undefined', async () => {
		const onUrlUpdate = vi.fn<OnUrlUpdateFunction>()
		const { result } = renderHook(() => useListFilters(ticketsFilters), {
			wrapper: wrap('?tags=web&q=nav', onUrlUpdate),
		})

		act(() => result.current[1]({ tags: undefined, statuses: ['done', 'open'] }))

		await vi.waitFor(() => expect(onUrlUpdate).toHaveBeenCalled())
		const params = onUrlUpdate.mock.lastCall?.[0].searchParams
		expect(params?.has('tags')).toBe(false)
		expect(params?.get('statuses')).toBe('done,open')
		expect(params?.get('q')).toBe('nav')
	})

	it('clears a filter set to an empty list or an empty string', async () => {
		const onUrlUpdate = vi.fn<OnUrlUpdateFunction>()
		const { result } = renderHook(() => useListFilters(ticketsFilters), {
			wrapper: wrap('?tags=web&q=nav', onUrlUpdate),
		})

		act(() => result.current[1]({ tags: [], q: '' }))

		await vi.waitFor(() => expect(onUrlUpdate).toHaveBeenCalled())
		const params = onUrlUpdate.mock.lastCall?.[0].searchParams
		expect(params?.has('tags')).toBe(false)
		expect(params?.has('q')).toBe(false)
	})
})

describe('remembered filters', () => {
	const memory = createListMemory()

	beforeEach(() => localStorage.clear())

	it('restores the filters last used on a list as url values', () => {
		rememberFilters(memory, LIST.TICKETS, { statuses: 'done,open', sort: 'title,asc' })

		expect(restoreFilters(memory, LIST.TICKETS, {})).toEqual({ statuses: 'done,open', sort: 'title,asc' })
	})

	it('forgets the search text and the ticket, which belong to one visit or one project', () => {
		rememberFilters(memory, LIST.PLANS, { q: 'nav', ticket: 'abc', tags: 'web' })

		expect(restoreFilters(memory, LIST.PLANS, {})).toEqual({ tags: 'web' })
	})

	it('leaves a link that already carries a filter alone', () => {
		rememberFilters(memory, LIST.TICKETS, { tags: 'web' })

		expect(restoreFilters(memory, LIST.TICKETS, { priority: 'high' })).toBeUndefined()
	})

	it('treats a link that only carries a search as already filtered', () => {
		rememberFilters(memory, LIST.TICKETS, { tags: 'web' })

		expect(restoreFilters(memory, LIST.TICKETS, { q: 'nav' })).toBeUndefined()
	})

	it('does not remember a value the list does not accept', () => {
		rememberFilters(memory, LIST.TICKETS, { statuses: 'bogus,done' })

		expect(restoreFilters(memory, LIST.TICKETS, {})).toEqual({ statuses: 'done' })
	})

	it('reads values the router already parsed as json', () => {
		rememberFilters(memory, LIST.TICKETS, { statuses: ['done', 'open'], archived: true })

		expect(restoreFilters(memory, LIST.TICKETS, {})).toEqual({ statuses: 'done,open' })
	})

	it('remembers clearing the filters, so they do not come back', () => {
		rememberFilters(memory, LIST.TICKETS, { tags: 'web' })
		rememberFilters(memory, LIST.TICKETS, {})

		expect(restoreFilters(memory, LIST.TICKETS, {})).toBeUndefined()
	})
})
