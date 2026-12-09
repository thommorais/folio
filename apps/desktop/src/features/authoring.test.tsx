import { describe, expect, it } from 'vitest'
import { click, mountApp, named, text, type, useAppTests } from '_/test/render-app'

useAppTests()

const body = () => text(document.querySelector('main'))

describe('Plan authoring', () => {
	it('creates a plan and opens it', async () => {
		const { history } = await mountApp('/projects/folio/plans')

		await click(named('New plan'))
		await type(document.querySelector<HTMLInputElement>('input[aria-label="Plan title"]'), 'Ship the app')
		await type(
			document.querySelector<HTMLTextAreaElement>('textarea[aria-label="Goal"]') as unknown as HTMLInputElement,
			'Everything reads',
		)
		await click(named('Create plan'))

		expect(history.get()).toBe('/projects/folio/plans/ship-the-app')
		expect(body()).toContain('Ship the app')
		expect(body()).toContain('Everything reads')
	})
})

describe('Knowledge authoring', () => {
	it('creates a note and opens it', async () => {
		const { history } = await mountApp('/knowledge')

		await click(named('New note'))
		await type(document.querySelector<HTMLInputElement>('input[aria-label="Note title"]'), 'Lock contention')
		await type(
			document.querySelector<HTMLTextAreaElement>(
				'textarea[aria-label="Body in markdown"]',
			) as unknown as HTMLInputElement,
			'One writer at a time.',
		)
		await type(document.querySelector<HTMLInputElement>('input[aria-label="Tags, comma separated"]'), 'bug, lock')
		await click(named('Create note'))

		expect(history.get()).toBe('/knowledge/lock-contention')
		expect(body()).toContain('Lock contention')
		expect(body()).toContain('bug')
	})
})

describe('Decision actions', () => {
	it('accepts a proposed decision', async () => {
		await mountApp('/projects/folio/decisions/2')

		await click(named('Accept'))

		expect(body()).toContain('Accepted')
		expect(named('Accept')).toBeUndefined()
	})
})
