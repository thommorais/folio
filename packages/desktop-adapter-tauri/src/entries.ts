import type { RecentRecord } from '@thom/desktop-core/domain/activity'
import { type Entry, entryHeadline } from '@thom/desktop-core/domain/entry'
import { EntriesError, type EntryDraft, type EntriesPort } from '@thom/desktop-core/ports/entries'
import { err, ok, type Safe } from '@thom/safe-return'
import { type EntryDto, type ProjectDto, type TicketDto, toEntry } from './dto'
import { type CallFailure, call, type Invoke } from './invoke'

const toEntriesError = (failure: CallFailure): EntriesError =>
	failure === 'not-found' ? EntriesError.NotFound : EntriesError.Unavailable

type ProjectRecords = {
	readonly project: ProjectDto
	readonly entries: readonly Entry[]
	readonly tickets: readonly TicketDto[]
}

const loadProject = async (invoke: Invoke, project: ProjectDto): Promise<Safe<ProjectRecords, CallFailure>> => {
	const [entries, tickets] = await Promise.all([
		call<EntryDto[]>(invoke, 'list_entries', { project: project.slug, ticket: null }),
		call<TicketDto[]>(invoke, 'list_tickets', { project: project.slug, includeArchived: true }),
	])
	if (!entries.success) return entries
	if (!tickets.success) return tickets
	return ok({ project, entries: entries.data.map(toEntry), tickets: tickets.data })
}

const toRecords = ({ project, entries, tickets }: ProjectRecords): readonly RecentRecord[] =>
	entries.map(entry => {
		const ticket = entry.ticketId ? tickets.find(item => item.id === entry.ticketId) : undefined
		return {
			id: entry.id,
			kind: entry.kind,
			headline: entryHeadline(entry),
			projectName: project.name,
			projectSlug: project.slug,
			...(ticket ? { ticketTitle: ticket.title, ticketSlug: ticket.slug } : {}),
			...(entry.slug === undefined ? {} : { slug: entry.slug }),
			branch: entry.branch,
			at: entry.createdAt,
		}
	})

const createTauriEntries = (invoke: Invoke): EntriesPort => ({
	list: async (project, { kind, ticket, plan }) => {
		const result = await call<EntryDto[]>(invoke, 'list_entries', {
			project,
			ticket: ticket ?? null,
			plan: plan ?? null,
			kind: kind ?? null,
		})
		return result.success ? ok(result.data.map(toEntry)) : err(toEntriesError(result.error))
	},
	save: async (project, entry, body) => {
		const result = await call<EntryDto>(invoke, 'save_entry', { project, entry, body })
		return result.success ? ok(toEntry(result.data)) : err(toEntriesError(result.error))
	},
	create: async (project, draft: EntryDraft) => {
		const result = await call<EntryDto>(invoke, 'create_entry', { project, draft })
		return result.success ? ok(toEntry(result.data)) : err(toEntriesError(result.error))
	},
	forTicket: async (project, ticket) => {
		const result = await call<EntryDto[]>(invoke, 'list_entries', {
			project,
			ticket,
			plan: null,
			kind: null,
		})
		return result.success ? ok(result.data.map(toEntry)) : err(toEntriesError(result.error))
	},
	recent: async limit => {
		const projects = await call<ProjectDto[]>(invoke, 'list_projects')
		if (!projects.success) return err(toEntriesError(projects.error))
		const loaded = await Promise.all(
			projects.data.filter(project => !project.archived).map(project => loadProject(invoke, project)),
		)
		const failed = loaded.find(result => !result.success)
		if (failed && !failed.success) return err(toEntriesError(failed.error))

		return ok(
			loaded
				.flatMap(result => (result.success ? toRecords(result.data) : []))
				.sort((a, b) => b.at.getTime() - a.at.getTime())
				.slice(0, limit),
		)
	},
})

export { createTauriEntries }
