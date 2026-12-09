import { createFixtureProjects } from '@thom/adapter-desktop-fixtures/projects'
import { err } from '@thom/safe-return'
import { describe, expect, it, vi } from 'vitest'
import { click, heading, mountApp, named, text, type, useAppTests } from '_/test/render-app'

useAppTests()

const body = () => text(document.querySelector('main'))

describe('Settings', () => {
	it('shows the general project fields and the honest local sections', async () => {
		await mountApp('/projects/folio/settings')

		expect(heading()).toBe('folio')
		expect(body()).toContain('General')
		expect(body()).toContain('Sync')
		expect(body()).toContain('Danger zone')
		expect(body()).not.toContain('Members')
	})

	it('renames the project and reloads the shell', async () => {
		await mountApp('/projects/folio/settings')

		await type(document.querySelector<HTMLInputElement>('#settings-name'), 'Folio App')
		await click(named('Save changes'))

		expect(heading()).toBe('Folio App')
		expect(body()).toContain('Saved')
	})

	it('updates the shell after a partial save and retries only the failed field', async () => {
		const projects = createFixtureProjects()
		const rename = vi.fn(projects.rename)
		const describe = vi.fn(projects.describe).mockResolvedValueOnce(err('unavailable'))
		await mountApp('/projects/folio/settings', { projects: { ...projects, rename, describe } })
		await type(document.querySelector('#settings-name'), 'New name')
		await type(document.querySelector('#settings-description'), 'New description')
		await click(named('Save changes'))
		expect(heading()).toBe('New name')
		expect(document.querySelector('[role="alert"]')).not.toBeNull()
		await click(named('Save changes'))
		expect(rename).toHaveBeenCalledTimes(1)
		expect(describe).toHaveBeenCalledTimes(2)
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
