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

const ticketPath = (project: string, ticket: string, focus?: string): string =>
	`${projectPath(project, 'tickets')}/${encodeURIComponent(ticket)}${focus === undefined ? '' : `?focus=${encodeURIComponent(focus)}`}`

const LINK_SCHEME = 'folio://'

const APP_PATH = /^\/[\w\-.%/]*$/

const ticketLink = (project: string, ticket: string): string => `${LINK_SCHEME}${ticketPath(project, ticket).slice(1)}`

const deepLinkPath = (url: string): string | undefined => {
	if (!url.startsWith(LINK_SCHEME)) return undefined
	const [rest = ''] = url.slice(LINK_SCHEME.length).split(/[?#]/)
	const path = `/${rest.replace(/\/+$/, '')}`
	if (!APP_PATH.test(path) || path.split('/').includes('..')) return undefined
	return path
}

export {
	deepLinkPath,
	homePath,
	PROJECT_SECTIONS,
	projectPath,
	ticketLink,
	ticketPath,
	WORKSPACE_SECTIONS,
	workspacePath,
}
export type { ProjectSection, WorkspaceSection }
