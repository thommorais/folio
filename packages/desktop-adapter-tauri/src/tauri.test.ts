import { EntriesError } from '@thom/desktop-core/ports/entries'
import { ProjectsError } from '@thom/desktop-core/ports/projects'
import { TicketsError } from '@thom/desktop-core/ports/tickets'
import { WorkspaceError } from '@thom/desktop-core/ports/workspace'
import { describe, expect, it, vi } from 'vitest'
import type { EntryDto, ProjectDto, TicketDto } from './dto'
import { createTauriEntries } from './entries'
import type { Invoke } from './invoke'
import { createTauriProjects } from './projects'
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
	started_at: null,
	closed_at: null,
	updated_by: '',
	archived_at: null,
	archived_by: '',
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
	external_ref: '',
	outcome: null,
	created_by: '',
	tags: [],
	created_at: createdAt,
	updated_at: createdAt,
	updated_by: '',
	archived: false,
	archived_at: null,
	archived_by: '',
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

describe('createTauriProjects', () => {
	it('creates a project by name', async () => {
		const invoke = vi.fn(async () => ({ ...project, slug: 'acme', name: 'Acme' })) as unknown as Invoke

		const result = await createTauriProjects(invoke).create('Acme')

		expect(invoke).toHaveBeenCalledWith('create_project', { name: 'Acme' })
		expect(result.success && result.data.slug).toBe('acme')
	})

	it('reports a name the domain rejects as invalid', async () => {
		const result = await createTauriProjects(fakeInvoke({ create_project: new Error('name is required') })).create(' ')

		expect(result).toEqual({ success: false, error: ProjectsError.Invalid })
	})

	it('renames, describes and archives a project', async () => {
		const invoke = fakeInvoke({
			rename_project: { ...project, name: 'Acme Web' },
			describe_project: { ...project, description: 'The web client.' },
			archive_project: { ...project, archived: true },
		})
		const projects = createTauriProjects(invoke)

		expect(await projects.rename('folio', 'Acme Web')).toMatchObject({ success: true, data: { name: 'Acme Web' } })
		expect(invoke).toHaveBeenCalledWith('rename_project', { project: 'folio', name: 'Acme Web' })

		expect(await projects.describe('folio', 'The web client.')).toMatchObject({
			success: true,
			data: { description: 'The web client.' },
		})
		expect(invoke).toHaveBeenCalledWith('describe_project', { project: 'folio', description: 'The web client.' })

		expect(await projects.setArchived('folio', true)).toMatchObject({ success: true, data: { archived: true } })
		expect(invoke).toHaveBeenCalledWith('archive_project', { project: 'folio', archived: true })
	})

	it('reports a missing project on rename', async () => {
		const result = await createTauriProjects(fakeInvoke({ rename_project: new Error('not found: project') })).rename(
			'gone',
			'Name',
		)

		expect(result).toEqual({ success: false, error: ProjectsError.NotFound })
	})
})

describe('createTauriTickets writes', () => {
	it('creates a ticket from a draft', async () => {
		const invoke = vi.fn(async () => ticketDto({ slug: 'rotate-keys', title: 'Rotate keys' })) as unknown as Invoke

		const result = await createTauriTickets(invoke).create('folio', {
			title: 'Rotate keys',
			body: '',
			priority: 'high',
			size: 3,
		})

		expect(invoke).toHaveBeenCalledWith('create_ticket', {
			project: 'folio',
			draft: { title: 'Rotate keys', body: '', priority: 'high', size: 3 },
		})
		expect(result.success && result.data.slug).toBe('rotate-keys')
	})

	it('sends a ticket edit and maps the saved ticket', async () => {
		const invoke = vi.fn(async () => ticketDto({ title: 'Renamed', priority: 'high' })) as unknown as Invoke

		const result = await createTauriTickets(invoke).edit('folio', 'how-dense', { title: 'Renamed', priority: 'high' })

		expect(invoke).toHaveBeenCalledWith('edit_ticket', {
			project: 'folio',
			ticket: 'how-dense',
			edit: { title: 'Renamed', priority: 'high' },
		})
		expect(result.success && [result.data.title, result.data.priority]).toEqual(['Renamed', 'high'])
	})

	it('sends a status change', async () => {
		const invoke = vi.fn(async () => ticketDto({ status: 'done' })) as unknown as Invoke

		const result = await createTauriTickets(invoke).setStatus('folio', 'how-dense', 'done')

		expect(invoke).toHaveBeenCalledWith('set_ticket_status', { project: 'folio', ticket: 'how-dense', status: 'done' })
		expect(result.success && result.data.status).toBe('done')
	})

	it('sends a resolved answer and maps the closed ticket', async () => {
		const invoke = vi.fn(async () =>
			ticketDto({ status: 'done', resolution: 'No layout library' }),
		) as unknown as Invoke

		const result = await createTauriTickets(invoke).resolve('folio', 'how-dense', 'No layout library', 'Detail')

		expect(invoke).toHaveBeenCalledWith('resolve_ticket', {
			project: 'folio',
			ticket: 'how-dense',
			answer: 'No layout library',
			detail: 'Detail',
		})
		expect(result.success && [result.data.status, result.data.resolution]).toEqual(['done', 'No layout library'])
	})

	it('reports a refused status change as a conflict', async () => {
		const result = await createTauriTickets(
			fakeInvoke({ set_ticket_status: new Error('conflict: a cancelled ticket cannot be reopened') }),
		).setStatus('folio', 'how-dense', 'open')

		expect(result).toEqual({ success: false, error: TicketsError.Conflict })
	})

	it('reports a title the domain rejects as invalid', async () => {
		const edit = (message: string) =>
			createTauriTickets(fakeInvoke({ edit_ticket: new Error(message) })).edit('folio', 'how-dense', { title: '' })

		expect(await edit('title is required')).toEqual({ success: false, error: TicketsError.Invalid })
		expect(await edit('title must be at most 200 characters')).toEqual({ success: false, error: TicketsError.Invalid })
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
					projectSlug: 'folio',
					ticketTitle: 'How dense does the graph get',
					ticketSlug: 'how-dense',
					branch: 'feat/search',
					at: new Date('2026-12-03T10:00:00Z'),
				},
			],
		})
		expect(invoke).not.toHaveBeenCalledWith('list_entries', { project: 'old', ticket: null, plan: null, kind: null })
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
