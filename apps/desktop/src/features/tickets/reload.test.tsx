import { createFixtureTickets } from '@thom/adapter-desktop-fixtures/tickets'
import type { TicketEdit } from '@thom/desktop-core/ports/tickets'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { click, mountApp, named, press, settle, text, type, useAppTests } from '_/test/render-app'

useAppTests()

const SLUG = 'draw-the-edges'
let now = 0

const field = (label: string) => document.querySelector<HTMLInputElement>(`input[aria-label="${label}"]`)!
const button = (label: string) =>
	[...document.querySelectorAll<HTMLElement>('main button')].find(item =>
		item.getAttribute('aria-label')?.startsWith(label),
	)

const editTitle = async () => {
	await click(named('More actions'))
	await click(
		[...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].find(item => text(item) === 'Edit title'),
	)
}

const open = async (path = `/projects/folio/tickets/${SLUG}`) => {
	const tickets = createFixtureTickets()
	await mountApp(path, { tickets })
	const comeBack = async () => {
		now += 10_000
		window.dispatchEvent(new Event('focus'))
		await settle()
	}
	return {
		tickets,
		comeBack,
		change: async (edit: TicketEdit) => {
			await tickets.edit('folio', SLUG, edit)
			await comeBack()
		},
	}
}

describe('return to the tickets page', () => {
	beforeEach(() => {
		now = Date.now()
		HTMLElement.prototype.showPopover = () => {}
		HTMLElement.prototype.hidePopover = () => {}
		vi.spyOn(Date, 'now').mockImplementation(() => now)
	})
	afterEach(() => {
		vi.restoreAllMocks()
		Reflect.deleteProperty(HTMLElement.prototype, 'showPopover')
		Reflect.deleteProperty(HTMLElement.prototype, 'hidePopover')
	})

	it('shows and marks what changed outside the app', async () => {
		const { tickets, comeBack } = await open()
		await tickets.setStatus('folio', SLUG, 'done')
		await comeBack()

		expect(text(named('Change status'))).toBe('Done')
		const marked = [...document.querySelectorAll('[data-highlight]')]
		expect(marked).toHaveLength(1)
		expect(marked[0]?.contains(named('Change status') ?? null)).toBe(true)
	})

	it('keeps the selected tab', async () => {
		const { change } = await open()
		const tab = [...document.querySelectorAll<HTMLElement>('main [role="tab"]')].find(
			item => text(item) === 'Children',
		)!
		await click(tab)

		await change({ priority: 'low' })

		expect(tab.getAttribute('aria-selected')).toBe('true')
	})

	it('keeps an assignee that is not saved yet', async () => {
		const { change } = await open()
		await click(button('Assignee'))
		await type(field('Assignee'), 'an')

		await change({ assignee: 'bob' })

		expect(field('Assignee').value).toBe('an')
	})

	it('keeps a title that is not saved yet', async () => {
		const { change } = await open()
		await editTitle()
		await type(field('Ticket title'), 'Half typed')

		await change({ title: 'Changed outside' })

		expect(field('Ticket title').value).toBe('Half typed')
	})

	it('does not undo an outside title when the untouched editor closes', async () => {
		const { tickets, change } = await open()
		await editTitle()

		await change({ title: 'Changed outside' })
		await press('Enter', field('Ticket title'))

		const saved = await tickets.get('folio', SLUG)
		expect(saved.success && saved.data.title).toBe('Changed outside')
	})

	it.each([
		['blur', (input: HTMLInputElement) => input.dispatchEvent(new FocusEvent('blur'))],
		['Enter', (input: HTMLInputElement) => press('Enter', input)],
	])('does not undo an outside change when an untouched field closes with %s', async (_name, close) => {
		const { tickets, change } = await open()
		await click(button('Assignee'))

		await change({ assignee: 'bob' })
		await close(field('Assignee'))
		await settle()

		const saved = await tickets.get('folio', SLUG)
		expect(saved.success && saved.data.assignee).toBe('bob')
	})
})
