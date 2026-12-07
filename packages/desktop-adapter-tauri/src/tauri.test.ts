import { EntriesError } from '@thom/desktop-core/ports/entries'
import { TicketsError } from '@thom/desktop-core/ports/tickets'
import { WorkspaceError } from '@thom/desktop-core/ports/workspace'
import { describe, expect, it, vi } from 'vitest'
import type { EntryDto, ProjectDto, TicketDto } from './dto'
import { createTauriEntries } from './entries'
import type { Invoke } from './invoke'
import { createTauriTickets } from './tickets'
import { createTauriWorkspace } from './workspace'

const project: ProjectDto = {
	id: 'p1',
	slug: 'folio',
	name: 'folio',
	description: '',
	client: '',
	domain: '',
	archived: false,
}

const ticketDto = (overrides: Partial<TicketDto> = {}): TicketDto => ({
	id: 't1',
	slug: 'how-dense',
	project_id: 'p1',
	title: 'How dense does the graph get',
	body: '',
	status: 'in_progress',
	priority: 'medium',
	size: null,
	note: '',
	resolution: '',
	parent_id: 't0',
	plan_id: null,
	depends_on: [],
	related_to: [],
	tags: ['design'],
	assignee: '',
	due_date: null,
	wayfinder: 'research',
	archived: false,
	created_at: '2026-12-01T10:00:00Z',
	updated_at: '2026-12-02T10:00:00Z',
	...overrides,
})

const entryDto = (id: string, createdAt: string, ticket: string | null): EntryDto => ({
	id,
	project_id: 'p1',
	ticket_id: ticket,
	plan_id: null,
	kind: 'log',
	slug: null,
	title: '',
	body: `# ${id}\nmore`,
	branch: 'feat/search',
	pr: '',
	created_by: '',
	tags: [],
	created_at: createdAt,
	updated_at: createdAt,
})

const fakeInvoke = (responses: Record<string, unknown>): Invoke =>
	vi.fn(async (command: string) => {
		const response = responses[command]
		if (response instanceof Error) throw response.message
		return response
	}) as unknown as Invoke

describe('createTauriTickets', () => {
	it('maps the ticket record to the domain shape', async () => {
		const invoke = fakeInvoke({ show_ticket: ticketDto() })

		const result = await createTauriTickets(invoke).get('folio', 'how-dense')

		expect(result).toMatchObject({
			success: true,
			data: { id: 't1', parentId: 't0', wayfinder: 'research', updatedAt: new Date('2026-12-02T10:00:00Z') },
		})
		expect(result.success && 'size' in result.data).toBe(false)
		expect(invoke).toHaveBeenCalledWith('show_ticket', { project: 'folio', ticket: 'how-dense' })
	})

	it('reports a missing ticket as not found', async () => {
		const result = await createTauriTickets(fakeInvoke({ show_ticket: new Error('not found: ticket') })).get(
			'folio',
			'gone',
		)

		expect(result).toEqual({ success: false, error: TicketsError.NotFound })
	})
})

describe('createTauriWorkspace', () => {
	it('reports a closed workspace', async () => {
		const result = await createTauriWorkspace(
			fakeInvoke({ workspace_status: new Error('open a workspace first') }),
		).status()

		expect(result).toEqual({ success: false, error: WorkspaceError.NotOpen })
	})

	it('tells a folder without a workspace from a folder that does not exist', async () => {
		const workspace = (message: string) =>
			createTauriWorkspace(fakeInvoke({ open_workspace: new Error(message) })).open('/somewhere')

		expect(await workspace('not found: folio.toml')).toEqual({ success: false, error: WorkspaceError.NoWorkspace })
		expect(await workspace('not found: No such file or directory (os error 2)')).toEqual({
			success: false,
			error: WorkspaceError.NotFound,
		})
	})

	it('creates a workspace in the given folder', async () => {
		const dto = { name: 'acme', root: '/Users/someone/acme', projects: 0, tickets: 0 }
		const invoke = vi.fn(async () => dto) as unknown as Invoke

		const result = await createTauriWorkspace(invoke).create('/Users/someone/acme', 'acme')

		expect(invoke).toHaveBeenCalledWith('create_workspace', { path: '/Users/someone/acme', name: 'acme' })
		expect(result).toEqual({ success: true, data: dto })
	})

	it('reports a folder that does not exist', async () => {
		const result = await createTauriWorkspace(
			fakeInvoke({ create_workspace: new Error('not found: No such file or directory') }),
		).create('/missing', 'acme')

		expect(result).toEqual({ success: false, error: WorkspaceError.NotFound })
	})
})

describe('createTauriEntries', () => {
	it('merges the newest entries of every project with their ticket titles', async () => {
		const invoke = fakeInvoke({
			list_projects: [project, { ...project, slug: 'old', archived: true }],
			list_entries: [entryDto('older', '2026-12-01T10:00:00Z', null), entryDto('newer', '2026-12-03T10:00:00Z', 't1')],
			list_tickets: [ticketDto()],
		})

		const result = await createTauriEntries(invoke).recent(1)

		expect(result).toEqual({
			success: true,
			data: [
				{
					id: 'newer',
					kind: 'log',
					headline: 'newer',
					projectName: 'folio',
					ticketTitle: 'How dense does the graph get',
					branch: 'feat/search',
					at: new Date('2026-12-03T10:00:00Z'),
				},
			],
		})
		expect(invoke).not.toHaveBeenCalledWith('list_entries', { project: 'old', ticket: null })
	})

	it('fails when one project cannot load', async () => {
		const invoke = fakeInvoke({
			list_projects: [project],
			list_entries: new Error('storage error: disk'),
			list_tickets: [],
		})

		expect(await createTauriEntries(invoke).recent(5)).toEqual({ success: false, error: EntriesError.Unavailable })
	})
})
