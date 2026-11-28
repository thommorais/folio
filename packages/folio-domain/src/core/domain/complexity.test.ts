import { describe, expect, it } from 'vitest'
import { anIssue } from '@thom/folio-domain/test/records'
import { artOf, complexityOf, IDLE_ART } from './complexity'

describe('complexityOf', () => {
	it('reads the size of the ticket and the sizes and count of its direct children', () => {
		const ticket = anIssue('t', { size: 5 })
		const children = [anIssue('a', { size: 3 }), anIssue('b', { size: 8 }), anIssue('c')]

		expect(complexityOf(ticket, children)).toEqual({ complexity: 5, childComplexity: 11, childCount: 3 })
	})

	it('counts an unsized ticket as zero', () => {
		expect(complexityOf(anIssue('t'), [])).toEqual({ complexity: 0, childComplexity: 0, childCount: 0 })
	})
})

describe('artOf', () => {
	it('falls back to the idle art when no ticket is shown', () => {
		expect(artOf(undefined)).toEqual(IDLE_ART)
	})

	it('grows the noise with the ticket complexity', () => {
		const calm = artOf({ complexity: 1, childComplexity: 0, childCount: 0 })
		const wild = artOf({ complexity: 8, childComplexity: 0, childCount: 0 })

		expect(wild.noise).toBeGreaterThan(calm.noise)
	})

	it('grows the circles with the children count and their complexity', () => {
		const lone = artOf({ complexity: 3, childComplexity: 0, childCount: 0 })
		const few = artOf({ complexity: 3, childComplexity: 3, childCount: 2 })
		const heavy = artOf({ complexity: 3, childComplexity: 20, childCount: 2 })

		expect(few.circles).toBeGreaterThan(lone.circles)
		expect(heavy.circles).toBeGreaterThan(few.circles)
	})

	it('keeps the noise and circles inside their bounds', () => {
		const empty = artOf({ complexity: 0, childComplexity: 0, childCount: 0 })
		const huge = artOf({ complexity: 1000, childComplexity: 1000, childCount: 1000 })

		expect(empty).toEqual({ circles: 24, noise: 0.1 })
		expect(huge).toEqual({ circles: 160, noise: 0.45 })
	})
})
