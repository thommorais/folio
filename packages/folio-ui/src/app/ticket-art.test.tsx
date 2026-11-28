import { act, renderHook } from '@testing-library/react'
import type { IssueId } from '@thom/folio-domain/core/domain/issue'
import { artOf, IDLE_ART } from '@thom/folio-domain/core/domain/complexity'
import { afterEach, describe, expect, it } from 'vitest'
import { clearTicketArt, showTicketArt, useTicketArt } from './ticket-art'

const a = 'a' as IssueId
const b = 'b' as IssueId

const heavy = { complexity: 8, childComplexity: 13, childCount: 4 }
const light = { complexity: 1, childComplexity: 0, childCount: 0 }

describe('ticket art', () => {
	afterEach(() => {
		clearTicketArt(a)
		clearTicketArt(b)
	})

	it('draws the idle art while no ticket is shown', () => {
		const { result } = renderHook(() => useTicketArt())

		expect(result.current).toEqual(IDLE_ART)
	})

	it('draws the art of the ticket being shown', () => {
		const { result } = renderHook(() => useTicketArt())

		act(() => showTicketArt(a, heavy))

		expect(result.current).toEqual(artOf(heavy))
	})

	it('goes back to the idle art when the ticket is cleared', () => {
		const { result } = renderHook(() => useTicketArt())

		act(() => showTicketArt(a, heavy))
		act(() => clearTicketArt(a))

		expect(result.current).toEqual(IDLE_ART)
	})

	it('keeps the art of the newer ticket when an older one is cleared late', () => {
		const { result } = renderHook(() => useTicketArt())

		act(() => showTicketArt(a, heavy))
		act(() => showTicketArt(b, light))
		act(() => clearTicketArt(a))

		expect(result.current).toEqual(artOf(light))
	})
})
