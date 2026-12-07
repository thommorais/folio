import { describe, expect, it } from 'vitest'
import { deepLinkPath, projectPath, ticketLink, ticketPath, workspacePath } from './route-paths'

describe('route paths', () => {
	it('builds workspace, project and ticket paths', () => {
		expect(workspacePath('my-work')).toBe('/my-work')
		expect(projectPath('folio')).toBe('/projects/folio')
		expect(projectPath('folio', 'tickets')).toBe('/projects/folio/tickets')
		expect(ticketPath('folio', 'how-dense')).toBe('/projects/folio/tickets/how-dense')
	})

	it('encodes slugs', () => {
		expect(ticketPath('a b', 'c/d')).toBe('/projects/a%20b/tickets/c%2Fd')
	})

	it('keeps a focused subtree on a ticket path', () => {
		expect(ticketPath('folio', 'how-dense', 'plan graph')).toBe('/projects/folio/tickets/how-dense?focus=plan%20graph')
		expect(ticketPath('folio', 'how-dense', undefined)).toBe('/projects/folio/tickets/how-dense')
	})
})

describe('deep links', () => {
	it('builds a folio link to a ticket', () => {
		expect(ticketLink('folio', 'how-dense')).toBe('folio://projects/folio/tickets/how-dense')
		expect(ticketLink('a b', 'c/d')).toBe('folio://projects/a%20b/tickets/c%2Fd')
	})

	it('turns a folio link into an app path', () => {
		expect(deepLinkPath('folio://projects/folio/tickets/how-dense')).toBe('/projects/folio/tickets/how-dense')
		expect(deepLinkPath('folio://projects/a%20b/tickets/c%2Fd')).toBe('/projects/a%20b/tickets/c%2Fd')
		expect(deepLinkPath('folio://inbox/')).toBe('/inbox')
		expect(deepLinkPath('folio://')).toBe('/')
	})

	it('drops the query and the fragment', () => {
		expect(deepLinkPath('folio://projects/folio/tickets/how-dense?tab=activity#top')).toBe(
			'/projects/folio/tickets/how-dense',
		)
	})

	it('refuses links of another scheme or that leave the app paths', () => {
		expect(deepLinkPath('https://example.com/projects/folio')).toBeUndefined()
		expect(deepLinkPath('folio://projects/../../etc')).toBeUndefined()
		expect(deepLinkPath('folio://projects/<script>')).toBeUndefined()
	})
})
