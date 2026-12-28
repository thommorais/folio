import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { heading, linkTo, mountApp, settle, useAppTests } from '_/test/render-app'

useAppTests()

type HappyWindow = typeof window & { readonly happyDOM: { readonly setURL: (url: string) => void } }

const setUrl = (url: string) => (window as HappyWindow).happyDOM.setURL(url)

const TICKET = '/projects/folio/tickets/make-the-work-legible'

const clickWith = async (element: Element | null, init: MouseEventInit = {}) => {
	const event = new MouseEvent('click', { bubbles: true, cancelable: true, composed: true, ...init })
	let handled = false
	const record = (late: Event) => {
		handled = late.defaultPrevented
		late.preventDefault()
	}
	window.addEventListener('click', record, { once: true })
	if (!element) throw new Error('element not found')
	element.dispatchEvent(event)
	await settle()
	return handled
}

describe('links in the packaged app', () => {
	let original = ''
	beforeEach(() => {
		original = window.location.href
		setUrl('tauri://localhost/')
	})
	afterEach(() => setUrl(original))

	it('opens a ticket without a page load', async () => {
		const { history } = await mountApp('/projects/folio/tickets')

		const handled = await clickWith(linkTo(TICKET))

		expect(handled).toBe(true)
		expect(history.get()).toBe(TICKET)
	})

	it('opens a sidebar page without a page load', async () => {
		const { history } = await mountApp('/')

		const handled = await clickWith(linkTo('/inbox'))

		expect(handled).toBe(true)
		expect(history.get()).toBe('/inbox')
		expect(heading()).toBe('Inbox')
	})

	it('leaves a modified click to the webview', async () => {
		const { history } = await mountApp('/projects/folio/tickets')

		const handled = await clickWith(linkTo(TICKET), { metaKey: true })

		expect(handled).toBe(false)
		expect(history.get()).toBe('/projects/folio/tickets')
	})

	it.each([
		{ href: 'https://example.com/inbox' },
		{ href: 'mailto:someone@example.com' },
		{ href: '/inbox', target: '_blank' },
		{ href: '/inbox', download: 'inbox' },
	])('leaves $href to the webview when it is not an app link', async attributes => {
		const { history } = await mountApp('/')
		const anchor = Object.assign(document.createElement('a'), attributes)
		document.body.append(anchor)

		const handled = await clickWith(anchor)

		expect(handled).toBe(false)
		expect(history.get()).toBe('/')
	})
})
