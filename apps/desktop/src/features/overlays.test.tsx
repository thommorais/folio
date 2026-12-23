import { createFixtureFeedback } from '@thom/adapter-desktop-fixtures/feedback'
import { FeedbackError } from '@thom/desktop-core/ports/feedback'
import { err } from '@thom/safe-return'
import { describe, expect, it, vi } from 'vitest'
import { NOTICE_MS } from '_/components/ui/notice'
import { click, mountApp, named, press, settle, text, type, useAppTests } from '_/test/render-app'

useAppTests()

const TICKET = '/projects/folio/tickets/plan-the-graph-view'
const dialog = () => document.querySelector<HTMLDialogElement>('dialog[open]')
const question = () => document.querySelector('[role="alertdialog"]')
const title = () => document.querySelector<HTMLInputElement>('#ticket-title')
const notice = () => document.querySelector('[role="status"]')
const undo = () => named('Undo', notice()!)
const row = (name: string) =>
	[...document.querySelectorAll('[role="treeitem"]')].find(item => text(item).includes(name))

const stubPopover = () => {
	HTMLElement.prototype.showPopover = () => {}
	HTMLElement.prototype.hidePopover = () => {}
}

const pressOutside = async () => {
	dialog()?.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }))
	await click(dialog())
}

const openNewTicket = async () => {
	const button = [...document.querySelectorAll<HTMLButtonElement>('main header button')].find(
		item => text(item) === 'New',
	)
	button?.focus()
	await click(button)
	return button
}

describe('new ticket dialog', () => {
	it('starts in the title and returns the focus when it closes', async () => {
		await mountApp(TICKET)
		const button = await openNewTicket()
		expect(document.activeElement).toBe(title())

		await press('Escape', title()!)

		expect(dialog()).toBeNull()
		expect(document.activeElement).toBe(button)
	})

	it.each([
		['Escape', () => press('Escape', title()!)],
		['a click outside', pressOutside],
		['Cancel', () => click(named('Cancel', dialog()!.querySelector('form')!))],
	])('asks before %s discards the text', async (_name, close) => {
		await mountApp(TICKET)
		await openNewTicket()
		await type(title(), 'Keep this text')

		await close()

		expect(question()).not.toBeNull()
		expect(title()?.value).toBe('Keep this text')

		await click(named('Keep editing'))
		expect(question()).toBeNull()
		expect(document.activeElement).toBe(title())

		await close()
		await click(named('Discard'))
		expect(dialog()).toBeNull()
	})

	it('stays open when a text selection ends outside', async () => {
		await mountApp(TICKET)
		await openNewTicket()

		title()?.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }))
		await click(dialog())

		expect(dialog()).not.toBeNull()
	})

	it('keeps the page and the palette shortcuts quiet', async () => {
		const { history } = await mountApp(TICKET)
		await openNewTicket()

		await press('j')
		window.dispatchEvent(new KeyboardEvent('keydown', { key: 'k', metaKey: true, bubbles: true }))
		await settle()

		expect(history.get()).toBe(TICKET)
		expect(document.querySelectorAll('dialog')).toHaveLength(1)
	})
})

describe('drop panel', () => {
	const panel = () => document.querySelector('[role="group"][aria-label="Filter"]')

	it('closes on Escape and returns the focus', async () => {
		await mountApp(TICKET)
		await click(named('Filter'))
		expect(panel()).not.toBeNull()

		await press('Escape', document.body)

		expect(panel()).toBeNull()
		expect(document.activeElement).toBe(named('Filter'))
	})

	it('closes on a press outside and not on a press inside', async () => {
		await mountApp(TICKET)
		await click(named('Filter'))

		panel()?.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }))
		await settle()
		expect(panel()).not.toBeNull()

		document.querySelector('main')?.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }))
		await settle()
		expect(panel()).toBeNull()
	})
})

describe('undo', () => {
	it('restores an archived ticket and opens it again', async () => {
		stubPopover()
		const { container, history } = await mountApp(TICKET)
		await click(named('More actions'))
		await click([...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].find(item => text(item) === 'Archive'))

		expect(text(notice())).toContain('Archived "Plan the graph view"')
		expect(row('Plan the graph view')).toBeUndefined()

		await click(undo())

		expect(history.get()).toBe(TICKET)
		expect(row('Plan the graph view')).toBeDefined()
		const saved = await container.tickets.get('folio', 'plan-the-graph-view')
		expect(saved.success && saved.data.archived).toBe(false)
	})

	it.each([
		['Dismiss', 'Feedback dismissed'],
		['Resolve', 'Feedback resolved'],
	])('reopens feedback after %s', async (action, message) => {
		const { container } = await mountApp('/projects/folio/feedback')

		await click(named(action))
		expect(text(notice())).toContain(message)
		expect(text(document.querySelector('main'))).toContain('No feedback with this status.')

		await click(undo())

		const saved = await container.feedback.get('folio', 'fb-tree')
		expect(saved.success && saved.data.status).toBe('open')
		expect(text(document.querySelector('main'))).toContain('The expansion state resets')
	})

	it('says when the undo failed', async () => {
		await mountApp('/projects/folio/feedback', {
			feedback: { ...createFixtureFeedback(), reopen: async () => err(FeedbackError.Unavailable) },
		})

		await click(named('Dismiss'))
		await click(undo())

		expect(text(notice())).toContain('The change was not undone. Try again.')
	})

	it('hides the message after its time, but not while the pointer is on it', async () => {
		await mountApp('/projects/folio/feedback')
		await click(named('Dismiss'))
		const card = notice()?.firstElementChild
		vi.useFakeTimers()
		try {
			card?.dispatchEvent(new MouseEvent('mouseenter'))
			await vi.advanceTimersByTimeAsync(10)
			await vi.advanceTimersByTimeAsync(NOTICE_MS * 2)
			expect(text(notice())).toContain('Feedback dismissed')

			card?.dispatchEvent(new MouseEvent('mouseleave'))
			await vi.advanceTimersByTimeAsync(10)
			await vi.advanceTimersByTimeAsync(NOTICE_MS)
			await vi.advanceTimersByTimeAsync(10)
			expect(text(notice())).toBe('')
		} finally {
			vi.useRealTimers()
		}
	})
})
