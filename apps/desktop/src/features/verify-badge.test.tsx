import { createFixtureEntries } from '@thom/adapter-desktop-fixtures/entries'
import type { Entry } from '@thom/desktop-core/domain/entry'
import { ok } from '@thom/safe-return'
import { describe, expect, it } from 'vitest'
import { mountApp, settle, text, useAppTests } from '_/test/render-app'

useAppTests()

const run = (passed: number, failed: number): Entry => ({
	id: 'run',
	projectId: 'folio',
	kind: 'log',
	title: '',
	body: 'run log',
	branch: '',
	pr: '',
	createdBy: 'demo',
	tags: [],
	createdAt: new Date('2026-12-05T10:00:00'),
	updatedAt: new Date('2026-12-05T10:00:00'),
	verify: { runId: 'run1', passed, failed },
})

const header = async (entry?: Entry) => {
	const port = createFixtureEntries()
	const entries = { ...port, forTicket: async () => ok(entry ? [entry] : []) }
	await mountApp('/projects/folio/tickets/prototype-the-rail', { entries })
	await settle()
	return text(document.querySelector('main'))
}

describe('verify badge', () => {
	it('counts the checks that passed', async () => {
		expect(await header(run(17, 0))).toContain('17 checks passed')
	})

	it('shows the failures over the passes', async () => {
		const shown = await header(run(16, 2))

		expect(shown).toContain('2 checks failed')
		expect(shown).not.toContain('checks passed')
	})

	it('uses the singular for one check', async () => {
		expect(await header(run(16, 1))).toContain('1 check failed')
	})

	it('uses the singular for one passing check', async () => {
		expect(await header(run(1, 0))).toContain('1 check passed')
	})

	it('shows nothing for a ticket with no run', async () => {
		expect(await header()).not.toMatch(/checks? (passed|failed)/)
	})
})

const marks = async () => {
	await mountApp('/projects/folio/tickets/how-dense-does-the-graph-get')
	await settle()
	return [...document.querySelectorAll<HTMLElement>('[role="treeitem"] [role="img"][aria-label*="check"]')].map(
		mark => [mark.getAttribute('aria-label'), text(mark)],
	)
}

describe('verify mark on tree rows', () => {
	it('counts the failures and shows only the mark for a pass', async () => {
		expect(await marks()).toEqual([
			['9 checks passed', ''],
			['1 check failed', '1'],
		])
	})
})
