import { describe, expect, it } from 'vitest'
import { click, mountApp, named, press, text, useAppTests } from '_/test/render-app'

useAppTests()

const header = () => document.querySelector('main header')
const tab = (label: string) =>
	[...document.querySelectorAll<HTMLElement>('main header [role="tab"]')].find(element => text(element) === label)!

describe('tickets header', () => {
	it('stays in place when the view changes', async () => {
		await mountApp('/projects/folio/tickets')
		const first = header()

		for (const view of ['Board', 'Map', 'List']) {
			await click(tab(view))

			expect(header()).toBe(first)
			expect(document.querySelectorAll('main header')).toHaveLength(1)
			expect(tab(view).getAttribute('aria-selected')).toBe('true')
			expect(named('New')).toBeDefined()
		}
	})

	it('leaves the tree alone when an arrow key is pressed on the switch', async () => {
		await mountApp('/projects/folio/tickets/make-the-work-legible')
		const row = () => document.querySelector('[role="treeitem"][aria-selected="true"]')
		const before = row()?.getAttribute('aria-expanded')

		await press(before === 'true' ? 'ArrowLeft' : 'ArrowRight', tab('List'))
		await click(tab('List'))

		expect(['true', 'false']).toContain(before)
		expect(row()?.getAttribute('aria-expanded')).toBe(before)
	})
})
