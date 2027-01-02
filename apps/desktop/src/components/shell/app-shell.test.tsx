import { DEMO_WORKSPACE } from '@thom/adapter-desktop-fixtures/workspace'
import type { LinksPort } from '@thom/desktop-core/ports/links'
import { WorkspaceError, type WorkspacePort } from '@thom/desktop-core/ports/workspace'
import { err, ok } from '@thom/safe-return'
import { describe, expect, it, vi } from 'vitest'
import {
	alert,
	click,
	heading,
	linkTo,
	mountApp,
	named,
	press,
	settle,
	text,
	type,
	useAppTests,
} from '_/test/render-app'
import { MARKDOWN_ONLY } from '_/test/test-container'
import { version } from '../../../src-tauri/tauri.conf.json'

useAppTests()

const sidebar = () => document.querySelector('aside')

const narrowToggle = (root: ParentNode = document) =>
	[...root.querySelectorAll<HTMLButtonElement>('button[aria-label="Toggle sidebar"]')].at(-1)

const linkSource = () => {
	let open: ((url: string) => void) | undefined
	const stop = vi.fn()
	const links: LinksPort = {
		onOpen: handler => {
			open = handler
			return stop
		},
	}
	return { links, stop, open: (url: string) => open?.(url) }
}

const closedWorkspace = (open: WorkspacePort['open'] = async () => ok(DEMO_WORKSPACE)) => {
	let opened = false
	const workspace: WorkspacePort = {
		status: async () => (opened ? ok(DEMO_WORKSPACE) : err(WorkspaceError.NotOpen)),
		open: vi.fn(async (path: string) => {
			const result = await open(path)
			opened = result.success
			return result
		}),
		create: vi.fn(async () => {
			opened = true
			return ok(DEMO_WORKSPACE)
		}),
	}
	return workspace
}

describe('shortcuts', () => {
	it('opens and closes the shortcut sheet with ?', async () => {
		await mountApp('/')

		await press('?')

		expect(document.querySelector('[role="dialog"]')).not.toBeNull()
		expect(text(document.querySelector('[role="dialog"]'))).toContain('Keyboard shortcuts')

		await press('Escape')

		expect(document.querySelector('[role="dialog"]')).toBeNull()
	})

	it('navigates with g then a key', async () => {
		const { history } = await mountApp('/')

		await press('g')
		await press('i')
		expect(history.get()).toBe('/inbox')

		await press('g')
		await press('t')
		expect(history.get()).toBe('/projects/folio/tickets')
	})
})

describe('app shell routes', () => {
	it('shows Home inside the shell at the root', async () => {
		await mountApp('/')

		expect(heading()).toBe('Home')
		expect(text(sidebar())).toContain('Demo workspace')
	})

	it('shows a workspace section placeholder', async () => {
		await mountApp('/inbox')

		expect(heading()).toBe('Inbox')
		expect(linkTo('/inbox')?.hasAttribute('data-active')).toBe(true)
	})

	it('shows the remaining workspace placeholder', async () => {
		await mountApp('/recent')

		expect(heading()).toBe('Recent')
	})

	it('shows a not found page inside the shell for an unknown URL', async () => {
		const { history } = await mountApp('/nowhere')

		expect(heading()).toBe('Page not found')
		expect(sidebar()).not.toBeNull()

		await click(named('Back to Home'))

		expect(history.get()).toBe('/')
		expect(heading()).toBe('Home')
	})
})

describe('sidebar', () => {
	it('counts unread inbox items, failed check runs and waiting reviews', async () => {
		await mountApp('/')

		expect(linkTo('/inbox')?.querySelector('[aria-label="1 unread"]')?.textContent).toBe('1')
		expect(text(linkTo('/checks'))).toContain('1 failed · 1 waiting')
	})

	it('shows no counts and no account when the workspace has no inbox, check runs or account', async () => {
		await mountApp('/', MARKDOWN_ONLY)

		expect(linkTo('/inbox')?.querySelector('[aria-label$="unread"]')).toBeNull()
		expect(text(linkTo('/checks'))).toBe('Checks')
		expect(text(sidebar())).not.toContain('Demo User')
		expect(named('Theme: system. Switch to light')).toBeDefined()
	})

	it('shows the version of the app without an account', async () => {
		await mountApp('/', MARKDOWN_ONLY)

		expect(text(sidebar()?.querySelector(`[aria-label="Version ${version}"]`))).toBe(`v${version}`)
	})

	it('opens the sections of the current project only', async () => {
		await mountApp('/projects/folio/tickets')

		expect(named('Hide sections: folio')?.getAttribute('aria-expanded')).toBe('true')
		expect(named('Show sections: Welligence Web')?.getAttribute('aria-expanded')).toBe('false')
		expect(linkTo('/projects/folio/tickets')?.getAttribute('aria-current')).toBe('page')
		expect(linkTo('/projects/welligence-web/tickets')).toBeNull()
	})

	it('shows and hides the sections of another project', async () => {
		await mountApp('/projects/folio/tickets')

		await click(named('Show sections: Welligence Web'))
		expect(linkTo('/projects/welligence-web/tickets')).not.toBeNull()

		await click(named('Hide sections: Welligence Web'))
		expect(linkTo('/projects/welligence-web/tickets')).toBeNull()
	})

	it('keeps a project opened by hand open while the page stays in the current project', async () => {
		await mountApp('/projects/folio/tickets')

		await click(named('Show sections: Scenarios'))
		await click(linkTo('/projects/folio/plans'))

		expect(named('Hide sections: folio')?.getAttribute('aria-expanded')).toBe('true')
		expect(named('Hide sections: Scenarios')?.getAttribute('aria-expanded')).toBe('true')
	})

	it('closes the open projects when the page leaves the current project', async () => {
		await mountApp('/projects/folio/tickets')

		await click(named('Show sections: Welligence Web'))
		await click(named('Show sections: Scenarios'))
		await click(linkTo('/projects/scenarios/plans'))

		expect(named('Show sections: folio')?.getAttribute('aria-expanded')).toBe('false')
		expect(named('Show sections: Welligence Web')?.getAttribute('aria-expanded')).toBe('false')
		expect(named('Hide sections: Scenarios')?.getAttribute('aria-expanded')).toBe('true')
		expect(linkTo('/projects/scenarios/plans')?.getAttribute('aria-current')).toBe('page')

		await click(linkTo('/inbox'))

		expect(sidebar()?.querySelectorAll('button[aria-expanded="true"]')).toHaveLength(0)
	})

	it('opens a closed project when a page inside it opens', async () => {
		const source = linkSource()
		await mountApp('/projects/folio/tickets', { links: source.links })

		await click(named('Hide sections: folio'))
		await click(linkTo('/inbox'))
		source.open('folio://projects/folio/plans')
		await settle()

		expect(named('Hide sections: folio')?.getAttribute('aria-expanded')).toBe('true')
		expect(linkTo('/projects/folio/plans')?.getAttribute('aria-current')).toBe('page')
	})

	it('keeps a closed project closed while the pages change inside it', async () => {
		const source = linkSource()
		await mountApp('/projects/folio/tickets', { links: source.links })

		await click(named('Hide sections: folio'))
		source.open('folio://projects/folio/tickets/how-dense-does-the-graph-get')
		await settle()

		expect(named('Show sections: folio')?.getAttribute('aria-expanded')).toBe('false')
	})

	it('marks a closed project that holds the current page', async () => {
		await mountApp('/projects/folio/tickets')

		expect(named('Hide sections: folio')?.hasAttribute('data-current')).toBe(false)

		await click(named('Hide sections: folio'))

		expect(named('Show sections: folio')?.hasAttribute('data-current')).toBe(true)
		expect(named('Show sections: Scenarios')?.hasAttribute('data-current')).toBe(false)
	})

	it('cycles the theme and keeps the choice', async () => {
		await mountApp('/')

		await click(named('Theme: system. Switch to light'))
		expect(document.documentElement.classList.contains('light')).toBe(true)
		expect(window.localStorage.getItem('folio.theme')).toBe('light')

		await click(named('Theme: light. Switch to dark'))
		expect(document.documentElement.classList.contains('dark')).toBe(true)
		expect(document.documentElement.classList.contains('light')).toBe(false)

		await click(named('Theme: dark. Switch to system'))
		expect(document.documentElement.className).toBe('')
		expect(window.localStorage.getItem('folio.theme')).toBe('system')
	})

	it('starts with the stored theme', async () => {
		window.localStorage.setItem('folio.theme', 'dark')
		await mountApp('/')

		expect(named('Theme: dark. Switch to system')).toBeDefined()
	})

	it('starts with the sidebar as it was left', async () => {
		window.localStorage.setItem('folio.sidebar', 'hidden')
		await mountApp('/')
		expect(sidebar()).toBeNull()

		await click(named('Toggle sidebar'))

		expect(sidebar()).not.toBeNull()
		expect(window.localStorage.getItem('folio.sidebar')).toBeNull()
	})

	it('collapses and restores the sidebar', async () => {
		await mountApp('/')

		await click(named('Toggle sidebar'))
		expect(sidebar()).toBeNull()
		expect(heading()).toBe('Home')

		await click(named('Toggle sidebar'))
		expect(sidebar()).not.toBeNull()
	})

	it('opens over a narrow window without changing the saved choice', async () => {
		window.localStorage.setItem('folio.sidebar', 'hidden')
		await mountApp('/')

		await click(narrowToggle())

		expect(sidebar()).not.toBeNull()
		expect(window.localStorage.getItem('folio.sidebar')).toBe('hidden')

		await click(narrowToggle(sidebar()!))

		expect(sidebar()).toBeNull()
		expect(window.localStorage.getItem('folio.sidebar')).toBe('hidden')
	})

	it('closes over a narrow window after navigation', async () => {
		window.localStorage.setItem('folio.sidebar', 'hidden')
		const { history } = await mountApp('/')
		await click(narrowToggle())

		await click(linkTo('/inbox', sidebar()!))

		expect(history.get()).toBe('/inbox')
		expect(sidebar()).toBeNull()
	})
})

describe('workspace', () => {
	it('asks for a folder when no workspace is open, then opens it', async () => {
		const workspace = closedWorkspace()
		await mountApp('/', { workspace })

		expect(text(document.querySelector('h1'))).toBe('Open a workspace')

		await type(document.querySelector<HTMLInputElement>('#workspace-path'), '  ~/work/folio  ')
		await click(named('Open'))

		expect(workspace.open).toHaveBeenCalledWith('~/work/folio')
		expect(window.localStorage.getItem('folio.workspace')).toBe('~/work/folio')
		expect(heading()).toBe('Home')
	})

	it('opens the folder chosen in the folder picker', async () => {
		const workspace = closedWorkspace()
		await mountApp('/', { workspace, folders: { pick: async () => '/Users/someone/notes' } })

		await click(named('Choose folder…'))

		expect(workspace.open).toHaveBeenCalledWith('/Users/someone/notes')
		expect(window.localStorage.getItem('folio.workspace')).toBe('/Users/someone/notes')
		expect(heading()).toBe('Home')
	})

	it('stays on the form when the folder picker is cancelled', async () => {
		const workspace = closedWorkspace()
		await mountApp('/', { workspace, folders: { pick: async () => undefined } })

		await click(named('Choose folder…'))

		expect(workspace.open).not.toHaveBeenCalled()
		expect(text(document.querySelector('h1'))).toBe('Open a workspace')
	})

	it('offers no folder picker where none exists', async () => {
		await mountApp('/', { workspace: closedWorkspace() })

		expect(named('Choose folder…')).toBeUndefined()
		expect(named('Open')).toBeDefined()
	})

	it('does not open an empty path', async () => {
		const workspace = closedWorkspace()
		await mountApp('/', { workspace })

		await type(document.querySelector<HTMLInputElement>('#workspace-path'), '   ')
		await click(named('Open'))

		expect(workspace.open).not.toHaveBeenCalled()
	})

	it('says why a folder did not open and keeps the form', async () => {
		const workspace = closedWorkspace(async () => err(WorkspaceError.NotFound))
		await mountApp('/', { workspace })

		await type(document.querySelector<HTMLInputElement>('#workspace-path'), '~/empty')
		await click(named('Open'))

		expect(text(alert())).toBe('This folder does not exist.')
		expect(text(document.querySelector('h1'))).toBe('Open a workspace')
		expect(window.localStorage.getItem('folio.workspace')).toBeNull()
	})

	it('opens the last workspace again on start', async () => {
		window.localStorage.setItem('folio.workspace', '~/work/folio')
		const workspace = closedWorkspace()
		await mountApp('/', { workspace })

		expect(workspace.open).toHaveBeenCalledWith('~/work/folio')
		expect(heading()).toBe('Home')
	})

	it('falls back to the form with the last path when it no longer opens', async () => {
		window.localStorage.setItem('folio.workspace', '~/moved')
		const workspace = closedWorkspace(async () => err(WorkspaceError.NotFound))
		await mountApp('/', { workspace })

		expect(text(document.querySelector('h1'))).toBe('Open a workspace')
		expect(document.querySelector<HTMLInputElement>('#workspace-path')?.value).toBe('~/moved')
	})

	it('shows a load error and loads again on retry', async () => {
		const status = vi
			.fn<WorkspacePort['status']>()
			.mockResolvedValueOnce(err(WorkspaceError.Unavailable))
			.mockResolvedValue(ok(DEMO_WORKSPACE))
		await mountApp('/', {
			workspace: { status, open: async () => ok(DEMO_WORKSPACE), create: async () => ok(DEMO_WORKSPACE) },
		})

		expect(text(alert())).toContain('Could not load the workspace.')

		await click(named('Retry'))

		expect(heading()).toBe('Home')
	})
})

describe('deep links', () => {
	it('opens a folio link inside the app', async () => {
		const source = linkSource()
		const { history } = await mountApp('/', { links: source.links })

		source.open('folio://projects/folio/tickets/how-dense-does-the-graph-get')
		await settle()

		expect(history.get()).toBe('/projects/folio/tickets/how-dense-does-the-graph-get')
		expect(heading()).toBe('Tickets')
	})

	it('ignores a link of another scheme', async () => {
		const source = linkSource()
		const { history } = await mountApp('/inbox', { links: source.links })

		source.open('https://example.com/projects/folio')
		await settle()

		expect(history.get()).toBe('/inbox')
	})
})

describe('switching the workspace', () => {
	const first = { name: 'First', root: '/first', projects: 3, tickets: 20, user: 'Demo User' }
	const second = { ...first, name: 'Second', root: '/second' }
	const mountSwitch = async (path: string | undefined, broken = false) => {
		let current = first
		const open = vi.fn<WorkspacePort['open']>(async target => {
			if (target === '/empty') return err(WorkspaceError.NoWorkspace)
			if (target === '/locked') return err(WorkspaceError.Unavailable)
			current = target === '/first' ? first : second
			return ok(current)
		})
		const workspace: WorkspacePort = {
			open,
			create: async () => ok(current),
			status: async () => (broken && current === second ? err(WorkspaceError.Unavailable) : ok(current)),
		}
		const { history } = await mountApp('/projects/folio/tickets', { workspace, folders: { pick: async () => path } })
		await click(named('Switch workspace: First'))
		return { history, open }
	}

	it('opens the chosen workspace on Home', async () => {
		const { history } = await mountSwitch('/second')

		expect(named('Switch workspace: Second')).toBeDefined()
		expect(history.get()).toBe('/')
		expect(window.localStorage.getItem('folio.workspace')).toBe('/second')
	})

	it.each([undefined, '/first'])('changes nothing when the choice is %s', async path => {
		const { history, open } = await mountSwitch(path)

		expect(open).not.toHaveBeenCalled()
		expect(history.get()).toBe('/projects/folio/tickets')
	})

	it('stays and says why when the folder does not open', async () => {
		const { history } = await mountSwitch('/locked')

		expect(named('Switch workspace: First')).toBeDefined()
		expect(history.get()).toBe('/projects/folio/tickets')
		expect(text(document.body)).toContain('The workspace did not change.')
		expect(window.localStorage.getItem('folio.workspace')).toBeNull()
	})

	it('opens the first workspace again when the second one does not load', async () => {
		const { open } = await mountSwitch('/second', true)

		expect(open.mock.calls).toEqual([['/second'], ['/first']])
		expect(named('Switch workspace: First')).toBeDefined()
	})

	it('goes back from a folder without a workspace', async () => {
		await mountSwitch('/empty')
		expect(heading()).toBe('Create a workspace')

		await click(named('Back to First'))

		expect(named('Switch workspace: First')).toBeDefined()
	})

	it('has no action without a folder picker', async () => {
		await mountApp('/')

		expect(named<HTMLButtonElement>('Switch workspace: Demo workspace')?.disabled).toBe(true)
	})
})
