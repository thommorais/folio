import { describe, expect, it } from 'vitest'
import { mountApp, settle, text, useAppTests } from '_/test/render-app'

useAppTests()

const tickets = (slug = '') => `/projects/folio/tickets${slug ? `/${slug}` : ''}`

const handle = (label: string) => document.querySelector<HTMLElement>(`[aria-label="${label}"]`)

const treePane = () => document.querySelector<HTMLElement>('main section[aria-labelledby="tickets-title"]')
const sidebar = () => document.querySelector<HTMLElement>('aside')

const drag = async (element: HTMLElement, from: number, to: number) => {
	const event = (type: string, clientX: number) =>
		new PointerEvent(type, { clientX, button: 0, bubbles: true, cancelable: true })
	element.dispatchEvent(event('pointerdown', from))
	window.dispatchEvent(event('pointermove', to))
	window.dispatchEvent(event('pointerup', to))
	await settle()
}

describe('panel resizing', () => {
	it('resizes the sidebar and remembers the width', async () => {
		window.localStorage.setItem('folio.panel.sidebar', '260')
		await mountApp('/')

		expect(sidebar()?.style.width).toBe('260px')

		await drag(handle('Resize sidebar')!, 200, 240)

		expect(sidebar()?.style.width).toBe('300px')
		expect(window.localStorage.getItem('folio.panel.sidebar')).toBe('300')
	})

	it('resizes the ticket list and remembers the width', async () => {
		window.localStorage.setItem('folio.panel.tree', '320')
		await mountApp(tickets())

		expect(treePane()?.style.width).toBe('320px')

		await drag(handle('Resize ticket list')!, 200, 180)

		expect(treePane()?.style.width).toBe('300px')
		expect(window.localStorage.getItem('folio.panel.tree')).toBe('300')
	})

	it('keeps the ticket list wide enough for its controls', async () => {
		window.localStorage.setItem('folio.panel.tree', '240')
		await mountApp(tickets())

		expect(treePane()?.style.width).toBe('288px')
		expect(handle('Expand all')).not.toBeNull()
	})

	it('offers a handle on the context panel', async () => {
		await mountApp(tickets('prototype-the-rail'))

		expect(handle('Resize context panel')).not.toBeNull()
		expect(text(document.querySelector('main aside'))).toContain('Siblings in Plan the graph view')
	})
})
