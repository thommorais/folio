import { createFixtureInbox } from '@thom/adapter-desktop-fixtures/inbox'
import type { InboxPort } from '@thom/desktop-core/ports/inbox'
import { ok } from '@thom/safe-return'
import { describe, expect, it } from 'vitest'
import { HIGHLIGHT_MS } from '_/components/ui/highlight'
import { click, mountApp, named, press, settle, text, type, useAppTests } from '_/test/render-app'

useAppTests()

const TICKET = '/projects/folio/tickets/draw-the-edges'
const marked = () =>
	[...document.querySelectorAll<HTMLElement>('[data-highlight]')].map(item => [item.dataset.highlight, text(item)])
const card = (slug: string) => document.querySelector(`[data-card="${slug}"]`)?.closest('li')
const button = (label: string) =>
	[...document.querySelectorAll<HTMLElement>('main button')].find(item =>
		item.getAttribute('aria-label')?.startsWith(label),
	)

describe('highlight', () => {
	it('marks a changed value for a short time', async () => {
		await mountApp(TICKET)
		expect(marked()).toEqual([])

		await click(button('Assignee'))
		const input = document.querySelector<HTMLInputElement>('input[aria-label="Assignee"]')!
		await type(input, 'ana')
		await press('Enter', input)

		expect(marked()).toEqual([['change', 'ana']])
		await new Promise(resolve => setTimeout(resolve, HIGHLIGHT_MS + 50))
		await settle()
		expect(marked()).toEqual([])
	})

	it('marks nothing when another ticket is opened', async () => {
		await mountApp(TICKET)

		await press('j')
		expect(marked()).toEqual([])
		await press('k')
		expect(marked()).toEqual([])
	})

	it('marks a card in its new column only', async () => {
		await mountApp('/projects/folio/tickets?view=board')
		expect(marked()).toEqual([])
		const select = card('draw-the-edges')!.querySelector('select')!

		select.value = 'done'
		select.dispatchEvent(new Event('change', { bubbles: true }))
		await settle()

		expect(marked()).toHaveLength(1)
		expect(card('draw-the-edges')?.dataset.highlight).toBe('change')
		expect(card('draw-the-edges')?.closest('section')?.getAttribute('aria-label')).toBe('Done')
	})

	it('marks a new ticket in the list', async () => {
		await mountApp('/projects/folio/tickets')
		await click([...document.querySelectorAll<HTMLElement>('main header button')].find(item => text(item) === 'New'))
		await type(document.querySelector<HTMLInputElement>('#ticket-title'), 'Fresh ticket')
		await click(named('Create ticket', document.querySelector('dialog')!))

		expect(marked()).toEqual([['arrive', 'Fresh ticket']])
	})

	it('marks a new Inbox item and keeps the others in place', async () => {
		const real = createFixtureInbox()
		let more = false
		const inbox: InboxPort = {
			...real,
			list: async () => {
				const result = await real.list()
				const [item] = result.success ? result.data : []
				return more && result.success && item
					? ok([{ ...item, id: 'new', title: 'New handoff' }, ...result.data])
					: result
			},
		}
		await mountApp('/inbox', { inbox })
		expect(marked()).toEqual([])

		more = true
		window.dispatchEvent(new Event('focus'))
		await settle()

		expect(marked()).toHaveLength(1)
		expect(marked()[0]?.[1]).toContain('New handoff')
	})
})
