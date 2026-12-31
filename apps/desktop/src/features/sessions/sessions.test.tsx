import { createFixtureSessions } from '@thom/adapter-desktop-fixtures/sessions'
import type { SessionEvent } from '@thom/desktop-core/domain/session'
import { SessionsError } from '@thom/desktop-core/ports/sessions'
import { err, ok } from '@thom/safe-return'
import { describe, expect, it, vi } from 'vitest'
import { refreshData } from '_/app/refresh'
import { alert, click, mountApp, named, settle, text, useAppTests } from '_/test/render-app'

useAppTests()

const body = () => text(document.querySelector('main'))

const pickTicket = async (value: string) => {
	const select = document.querySelector<HTMLSelectElement>('select[aria-label="Ticket"]')!
	select.value = value
	select.dispatchEvent(new Event('change', { bubbles: true }))
	await settle()
}

const demo = '/projects/folio/sessions/demo-session'

describe('Sessions', () => {
	it('lists the sessions and asks to select one', async () => {
		await mountApp('/projects/folio/sessions')

		expect(body()).toContain('Demo session')
		expect(body()).toContain('4 events')
		expect(body()).toContain('Live capture')
		expect(body()).toContain('Select a session to read it.')
	})

	it('replays the timeline of a session', async () => {
		await mountApp(demo)

		expect(body()).toContain('Add a retry to the demo client.')
		expect(body()).toContain('/demo/client.ts')
		expect(body()).toContain('Added one retry.')
	})

	it('says so when the session does not exist', async () => {
		await mountApp('/projects/folio/sessions/nope')

		expect(body()).toContain('This session does not exist')
	})

	it('offers a retry when the list does not load', async () => {
		const sessions = { ...createFixtureSessions(), list: async () => err(SessionsError.Unavailable) }

		await mountApp('/projects/folio/sessions', { sessions })

		expect(body()).toContain('Could not load the sessions.')
	})

	it('copies the id of the session', async () => {
		await mountApp(demo)
		const writeText = vi.spyOn(navigator.clipboard, 'writeText').mockResolvedValue(undefined)

		await click(named('Copy id'))

		expect(writeText).toHaveBeenLastCalledWith('demo-session')
		expect(named('Copied')).toBeDefined()
	})

	it('summarizes only after the session has a ticket', async () => {
		await mountApp(demo)
		const summarize = () => named<HTMLButtonElement>('Summarize to a log')!
		expect(summarize().disabled).toBe(true)

		await pickTicket('how-dense-does-the-graph-get')
		await click(named('Attach'))

		expect(summarize().disabled).toBe(false)
		await click(summarize())
		expect(body()).toContain('Log written on the ticket.')
	})

	it('reports an action that fails', async () => {
		const sessions = { ...createFixtureSessions(), attach: async () => err(SessionsError.Unavailable) }
		await mountApp(demo, { sessions })

		await pickTicket('how-dense-does-the-graph-get')
		await click(named('Attach'))

		expect(text(alert())).toBe('The action did not work.')
	})

	it('keeps an open subagent block open across a refresh', async () => {
		const sessions = createFixtureSessions()
		const step = (seq: number, sidechain: boolean): SessionEvent => ({
			seq,
			kind: 'message',
			actor: 'agent',
			at: new Date(),
			payload: { role: 'assistant', text: `step ${seq}` },
			sidechain,
		})
		const get: typeof sessions.get = async (project, reference) => {
			const found = await sessions.get(project, reference)
			return found.success ? ok({ session: found.data.session, events: [step(1, false), step(2, true)] }) : found
		}
		await mountApp(demo, { sessions: { ...sessions, get } })
		const block = () => document.querySelector('details')!
		block().open = true
		block().dispatchEvent(new Event('toggle'))
		await settle()

		refreshData()
		await settle()

		expect(block().open).toBe(true)
	})
})
