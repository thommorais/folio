import { describe, expect, it } from 'vitest'
import { click, mountApp, named, settle, text, type, useAppTests } from '_/test/render-app'

useAppTests()

const main = () => document.querySelector('main')
const pressed = () => [...document.querySelectorAll('main [aria-pressed="true"]')].map(element => text(element).trim())

describe('new plan form', () => {
	it('opens below the header and starts in the title', async () => {
		await mountApp('/projects/folio/plans')

		await click(named('New plan'))
		await settle()

		const title = document.querySelector<HTMLInputElement>('main input[aria-label="Plan title"]')
		expect(title).not.toBeNull()
		expect(title?.closest('header')).toBeNull()
		expect(document.activeElement).toBe(title)
	})

	it('shows the status that it saves', async () => {
		await mountApp('/projects/folio/plans')

		await click(named('New plan'))
		const shown = document.querySelector<HTMLSelectElement>('main select[aria-label="Status"]')?.value
		await type(document.querySelector<HTMLInputElement>('main input[aria-label="Plan title"]'), 'Ship the fixes')
		await click(named('Create plan'))

		expect(shown).toBe('active')
		expect(text(document.querySelector('main a[href$="/plans/ship-the-fixes"]'))).toContain('active')
		expect(named('Create plan')).toBeUndefined()
	})
})

describe('nothing selected', () => {
	it.each([
		['/projects/folio/plans', 'Select a plan to read it.', 'No plans yet'],
		['/knowledge', 'Select a note to read it.', 'No notes yet'],
		['/projects/folio/decisions', 'Select a decision to read it.', 'No decisions recorded'],
	])('asks for a selection on %s when the list has items', async (path, hint, empty) => {
		await mountApp(path)

		expect(text(main())).toContain(hint)
		expect(text(main())).not.toContain(empty)
	})

	it('explains an empty decision status', async () => {
		await mountApp('/projects/folio/decisions')

		await click(named('Retired'))

		expect(pressed()[0]).toContain('Retired')
		expect(text(main())).toContain('No decisions with this status.')
	})

	it('explains a note search without results', async () => {
		await mountApp('/knowledge')

		await type(document.querySelector<HTMLInputElement>('main input[type="search"]'), 'zzz')

		expect(text(main())).toContain('No notes match this search.')
	})
})

describe('option switch', () => {
	it('marks only the selected option', async () => {
		await mountApp('/inbox')
		expect(pressed()).toEqual(['By project'])

		await click(named('By kind'))

		expect(pressed()).toEqual(['By kind'])
	})
})

describe('counts', () => {
	it('uses the singular for one item', async () => {
		await mountApp('/projects/folio/feedback')

		expect(text(main())).toContain('1 item')
		expect(text(main())).not.toContain('1 items')
		expect(text(main())).toContain('1 reply')
	})
})
