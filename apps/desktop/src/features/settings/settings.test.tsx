import { describe, expect, it } from 'vitest'
import { click, heading, mountApp, named, text, type, useAppTests } from '_/test/render-app'

useAppTests()

const body = () => text(document.querySelector('main'))

describe('Settings', () => {
	it('shows the general project fields and the honest local sections', async () => {
		await mountApp('/projects/folio/settings')

		expect(heading()).toBe('folio')
		expect(body()).toContain('General')
		expect(body()).toContain('Members')
		expect(body()).toContain('A local workspace has no member list')
		expect(body()).toContain('Share links')
		expect(body()).toContain('Danger zone')
	})

	it('renames the project and reloads the shell', async () => {
		await mountApp('/projects/folio/settings')

		await type(document.querySelector<HTMLInputElement>('#settings-name'), 'Folio App')
		await click(named('Save changes'))

		expect(heading()).toBe('Folio App')
		expect(body()).toContain('Saved')
	})

	it('shows the git status and commits from the settings', async () => {
		await mountApp('/projects/folio/settings')

		expect(body()).toContain('Sync')
		expect(body()).toContain('branch feat/desktop-finish-integration')
		expect(body()).toContain('clean')

		await type(document.querySelector<HTMLInputElement>('input[aria-label="Commit message"]'), 'docs: sync')
		await click(named('Commit'))

		expect(body()).toContain('committed: docs: sync')
	})

	it('archives the project after a confirmation', async () => {
		const { history } = await mountApp('/projects/folio/settings')

		await click(named('Archive project'))
		await click(named('Confirm archive'))

		expect(history.get()).toBe('/')
		expect(body()).toContain('Welligence Web')
		expect(body()).not.toContain('folioShared workspace')
	})
})
