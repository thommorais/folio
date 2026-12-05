import { invoke } from '@tauri-apps/api/core'
import type { Project, Ticket, Workspace } from './types'

export const api = {
	openWorkspace: (path: string) => invoke<Workspace>('open_workspace', { path }),
	workspaceStatus: () => invoke<Workspace>('workspace_status'),
	listProjects: () => invoke<Project[]>('list_projects'),
	listTickets: (project: string, includeArchived = false) =>
		invoke<Ticket[]>('list_tickets', { project, includeArchived }),
	showTicket: (project: string, ticket: string) =>
		invoke<Ticket>('show_ticket', { project, ticket }),
}
