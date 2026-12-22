import { describe, expect, it } from 'vitest'
import { click, linkTo, mountApp, named, press, settle, text, useAppTests } from '_/test/render-app'

useAppTests()

const BOARD = '/projects/folio/tickets?view=board'
const ticket = (slug: string) => `/projects/folio/tickets/${slug}?view=board`
const panel = () => document.querySelector<HTMLElement>('aside[aria-label="Ticket"]')
const panelTitle = () => text(panel()?.querySelector('section[aria-label] h2'))
const card = (slug: string) => document.querySelector<HTMLElement>(`[data-card="${slug}"]`)

describe('ticket panel over the board', () => {
	it('opens a card over the board and marks it', async () => {
		await mountApp(BOARD)
		expect(panel()).toBeNull()

		await click(card('plan-the-graph-view'))

		expect(panelTitle()).toBe('Plan the graph view')
		expect(document.activeElement).toBe(panel())
		expect(card('plan-the-graph-view')?.getAttribute('aria-current')).toBe('true')
		expect(document.querySelector('section[aria-label="Open"]')).not.toBeNull()
	})

	it('replaces the ticket when another card is opened', async () => {
		const { history } = await mountApp(ticket('plan-the-graph-view'))

		await click(card('search-ranking-ignores-recency'))

		expect(history.get()).toBe(ticket('search-ranking-ignores-recency'))
		expect(panelTitle()).toBe('Search ranking ignores recency')
		expect(document.querySelectorAll('[data-card][aria-current]')).toHaveLength(1)
	})

	it.each([
		['Escape', () => press('Escape', panel()!)],
		['the close button', () => click(named('Close ticket'))],
	])('closes with %s and returns the focus to the card', async (_name, close) => {
		const { history } = await mountApp(ticket('plan-the-graph-view'))

		await close()

		expect(panel()).toBeNull()
		expect(history.get()).toBe(BOARD)
		expect(document.activeElement).toBe(card('plan-the-graph-view'))
	})

	it('stays open when Escape is pressed in a field', async () => {
		await mountApp(ticket('plan-the-graph-view'))

		await press('Escape', document.querySelector('[data-card]')!.parentElement!.querySelector('select')!)

		expect(panel()).not.toBeNull()
	})

	it('keeps the board while it goes to a child', async () => {
		const { history } = await mountApp(ticket('make-the-work-legible'))
		await click(
			[...panel()!.querySelectorAll<HTMLElement>('[role="tab"]')].find(tab => text(tab).startsWith('Children')),
		)

		await click(linkTo(ticket('plan-the-graph-view'), panel()!))

		expect(history.get()).toBe(ticket('plan-the-graph-view'))
		expect(panelTitle()).toBe('Plan the graph view')
	})

	it('shows the new status when the open card moves', async () => {
		await mountApp(ticket('draw-the-edges'))
		const select = card('draw-the-edges')!.parentElement!.querySelector('select')!

		select.value = 'done'
		select.dispatchEvent(new Event('change', { bubbles: true }))
		await settle()

		expect(text(named('Change status', panel()!))).toBe('Done')
	})

	it('returns to the ticket of the list', async () => {
		const { history } = await mountApp('/projects/folio/tickets/draw-the-edges')

		await click(named('Board'))
		expect(history.get()).toBe(BOARD)
		expect(panel()).toBeNull()

		await click(named('List'))
		expect(history.get()).toBe('/projects/folio/tickets/draw-the-edges')
	})
})
