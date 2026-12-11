import { createFixtureDecisions, DEMO_DECISIONS } from '@thom/adapter-desktop-fixtures/decisions'
import { describe, expect, it } from 'vitest'
import { click, mountApp, named, settle, text, type, useAppTests } from '_/test/render-app'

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

	it('edits a plan in place', async () => {
		await mountApp('/projects/folio/plans/make-the-work-legible')

		await click(named('Edit'))
		await type(document.querySelector<HTMLInputElement>('input[aria-label="Plan title"]')!, 'Legibility plan')
		await click(named('Save'))
		await settle()

		expect(body()).toContain('Legibility plan')
	})

	it('adds a step ticket from the plan', async () => {
		const { history } = await mountApp('/projects/folio/plans/make-the-work-legible')

		await click(named('Add a step'))
		await type(document.querySelector<HTMLInputElement>('input[aria-label="Step title"]')!, 'Write the step')
		await click(named('Create step'))

		expect(history.get()).toBe('/projects/folio/tickets/write-the-step')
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

	it('edits a note in place', async () => {
		await mountApp('/knowledge/stitch-branch-conflicts')

		await click(named('Edit'))
		await type(document.querySelector<HTMLInputElement>('input[aria-label="Note title"]')!, 'Merging branches')
		await click(named('Save'))
		await settle()

		expect(body()).toContain('Merging branches')
	})
})

describe('Decision revisions', () => {
	it('revises a decision and bumps its version', async () => {
		await mountApp('/projects/folio/decisions/2')

		await click(named('Revise'))
		await type(document.querySelector<HTMLInputElement>('input[aria-label="Decision title"]')!, 'Revised title')
		await click(named('Save revision'))
		await settle()

		expect(body()).toContain('Revised title')
		expect(body()).toContain('version 2')
	})
})

describe('Decision actions', () => {
	it('keeps status and version history scoped to the project', async () => {
		const first = DEMO_DECISIONS.find(item => item.number === 2)!
		const other = { ...first, projectId: 'scenarios', id: 'other', title: 'Another proposal' }
		const { history } = await mountApp('/projects/folio/decisions/2', {
			decisions: createFixtureDecisions([first, other]),
		})
		await click(named('Accept'))
		history.set({ value: '/projects/scenarios/decisions/2' })
		await settle()
		expect(body()).toContain(other.title)
		expect(body()).not.toContain(first.title)
		expect(named('Accept')).toBeDefined()
	})

	it('accepts a proposed decision', async () => {
		await mountApp('/projects/folio/decisions/2')

		await click(named('Accept'))

		expect(body()).toContain('Accepted')
		expect(named('Accept')).toBeUndefined()
	})
})
