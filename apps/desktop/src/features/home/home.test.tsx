import { createFixtureEntries } from '@thom/adapter-desktop-fixtures/entries'
import { createFixtureInbox, DEMO_INBOX } from '@thom/adapter-desktop-fixtures/inbox'
import { EntriesError, type EntriesPort } from '@thom/desktop-core/ports/entries'
import { err } from '@thom/safe-return'
import { describe, expect, it, vi } from 'vitest'
import { alert, click, heading, linkTo, mountApp, named, text, useAppTests } from '_/test/render-app'
import { MARKDOWN_ONLY } from '_/test/test-container'

useAppTests()

const section = (title: string) =>
	[...document.querySelectorAll('main section')].find(element => text(element.querySelector('h2')) === title)

const rows = (title: string) => [...(section(title)?.querySelectorAll('li') ?? [])].map(row => text(row))

describe('Home', () => {
	it('shows the workspace name next to the title', async () => {
		await mountApp('/')

		expect(heading()).toBe('Home')
		expect(text(document.querySelector('main header'))).toContain('Demo workspace')
	})

	it('lists only the unread inbox items under Needs you', async () => {
		await mountApp('/')

		const needsYou = rows('Needs you')
		expect(needsYou).toHaveLength(1)
		expect(needsYou[0]).toContain('Ticket with a handoff note · Scenarios')
		expect(needsYou[0]).toContain('Next: fix the pagination test, then open the PR.')
		expect(needsYou[0]).toContain('3h')
		expect(text(section('Needs you'))).toContain('1 · from the Inbox')
	})

	it('says when nothing waits on the user', async () => {
		await mountApp('/', { inbox: createFixtureInbox(DEMO_INBOX.map(item => ({ ...item, unread: false }))) })

		expect(rows('Needs you')).toEqual(['Nothing waits on you.'])
	})

	it('leaves out Needs you when the workspace has no inbox', async () => {
		await mountApp('/', MARKDOWN_ONLY)

		expect(section('Needs you')).toBeUndefined()
		expect(rows('Projects')).toHaveLength(3)
	})

	it('gives each project its tickets in flight and last activity', async () => {
		await mountApp('/')

		const [folio, web, scenarios] = rows('Projects')
		expect(folio).toContain('5 in flight')
		expect(folio).toContain('last activity 2h')
		expect(web).toContain('0 in flight')
		expect(web).toContain('no activity yet')
		expect(scenarios).toContain('1 in flight')
	})

	it('opens a project from its row', async () => {
		const { history } = await mountApp('/')

		await click(linkTo('/projects/welligence-web', section('Projects')))

		expect(history.get()).toBe('/projects/welligence-web')
		expect(heading()).toBe('Welligence Web · Overview')
	})

	it('lists recent records newest first with their project and ticket', async () => {
		await mountApp('/')

		const recent = rows('Recent across projects')
		expect(recent).toHaveLength(4)
		expect(recent[0]).toContain('Real maps in this workspace top out around 12 children')
		expect(recent[0]).toContain('folio › How dense does the graph get')
		expect(recent[3]).toContain('Search repository landed, benchmarks pending')
		expect(recent[3]).not.toContain('›')
	})

	it('says when there are no records yet', async () => {
		await mountApp('/', { entries: createFixtureEntries([]) })

		expect(rows('Recent across projects')).toEqual(['No records yet.'])
	})

	it('shows a load error and loads again on retry', async () => {
		const fixture = createFixtureEntries()
		const recent = vi
			.fn<EntriesPort['recent']>()
			.mockResolvedValueOnce(err(EntriesError.Unavailable))
			.mockImplementation(fixture.recent)
		await mountApp('/', { entries: { ...fixture, recent } })

		expect(text(alert())).toContain('Could not load Home.')
		expect(section('Needs you')).toBeUndefined()

		await click(named('Retry'))

		expect(alert()).toBeNull()
		expect(rows('Recent across projects')).toHaveLength(4)
	})
})
