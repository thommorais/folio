import { describe, expect, it } from 'vitest'
import { projectPath, ticketPath, workspacePath } from './route-paths'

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
})
