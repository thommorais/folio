const PROJECT_SECTIONS = ['overview', 'tickets', 'plans', 'docs', 'activity', 'journal', 'decisions', 'feedback'] as const

type ProjectSection = (typeof PROJECT_SECTIONS)[number]

const WORKSPACE_SECTIONS = ['inbox', 'my-work', 'recent', 'knowledge', 'checks'] as const

type WorkspaceSection = (typeof WORKSPACE_SECTIONS)[number]

const homePath = (): string => '/'

const workspacePath = (section: WorkspaceSection): string => `/${section}`

const projectPath = (project: string, section: ProjectSection = 'overview'): string =>
	section === 'overview'
		? `/projects/${encodeURIComponent(project)}`
		: `/projects/${encodeURIComponent(project)}/${section}`

const ticketPath = (project: string, ticket: string): string =>
	`${projectPath(project, 'tickets')}/${encodeURIComponent(ticket)}`

export { homePath, PROJECT_SECTIONS, projectPath, ticketPath, WORKSPACE_SECTIONS, workspacePath }
export type { ProjectSection, WorkspaceSection }
