const PROJECT_SECTIONS = [
	'overview',
	'tickets',
	'plans',
	'docs',
	'activity',
	'journal',
	'decisions',
	'interviews',
	'feedback',
	'sessions',
] as const

type ProjectSection = (typeof PROJECT_SECTIONS)[number]

const WORKSPACE_SECTIONS = ['inbox', 'my-work', 'recent', 'knowledge', 'checks'] as const

type WorkspaceSection = (typeof WORKSPACE_SECTIONS)[number]

const homePath = (): string => '/'

const workspacePath = (section: WorkspaceSection): string => `/${section}`

const checkRunPath = (run: string): string => `${workspacePath('checks')}?run=${encodeURIComponent(run)}`

const projectPath = (project: string, section: ProjectSection = 'overview'): string =>
	section === 'overview'
		? `/projects/${encodeURIComponent(project)}`
		: `/projects/${encodeURIComponent(project)}/${section}`

const ticketPath = (project: string, ticket: string, focus?: string): string =>
	`${projectPath(project, 'tickets')}/${encodeURIComponent(ticket)}${focus === undefined ? '' : `?focus=${encodeURIComponent(focus)}`}`

const ticketFullPath = (project: string, ticket: string): string => `${ticketPath(project, ticket)}/full`

const planPath = (project: string, plan?: string): string =>
	plan === undefined ? projectPath(project, 'plans') : `${projectPath(project, 'plans')}/${encodeURIComponent(plan)}`

const docPath = (project: string, doc?: string): string =>
	doc === undefined ? projectPath(project, 'docs') : `${projectPath(project, 'docs')}/${encodeURIComponent(doc)}`

const logPath = (project: string, entry: string): string =>
	`/projects/${encodeURIComponent(project)}/logs/${encodeURIComponent(entry)}`

const journalEntryPath = (project: string, entry?: string): string =>
	entry === undefined
		? projectPath(project, 'journal')
		: `${projectPath(project, 'journal')}/${encodeURIComponent(entry)}`

const decisionPath = (project: string, reference?: number | string): string =>
	reference === undefined
		? projectPath(project, 'decisions')
		: `${projectPath(project, 'decisions')}/${encodeURIComponent(String(reference))}`

const sessionPath = (project: string, session?: string): string =>
	session === undefined
		? projectPath(project, 'sessions')
		: `${projectPath(project, 'sessions')}/${encodeURIComponent(session)}`

const settingsPath = (project: string): string => `${projectPath(project)}/settings`

const searchPath = (query?: string, kind?: string): string => {
	const params = new URLSearchParams()
	if (query !== undefined && query.trim() !== '') params.set('q', query.trim())
	if (kind !== undefined) params.set('kind', kind)
	const search = params.toString()
	return search === '' ? '/search' : `/search?${search}`
}

const activityPath = (project: string): string => projectPath(project, 'activity')

const knowledgePath = (note?: string): string =>
	note === undefined ? workspacePath('knowledge') : `${workspacePath('knowledge')}/${encodeURIComponent(note)}`

const interviewPath = (project: string, interview?: string): string =>
	interview === undefined
		? `/projects/${encodeURIComponent(project)}/interviews`
		: `/projects/${encodeURIComponent(project)}/interviews/${encodeURIComponent(interview)}`

const LINK_SCHEME = 'folio://'

const APP_PATH = /^\/[\w\-.%/]*$/

const appLink = (path: string): string => `${LINK_SCHEME}${path.slice(1)}`

const ticketLink = (project: string, ticket: string): string => appLink(ticketPath(project, ticket))

const deepLinkPath = (url: string): string | undefined => {
	if (!url.startsWith(LINK_SCHEME)) return undefined
	const [rest = ''] = url.slice(LINK_SCHEME.length).split(/[?#]/)
	const path = `/${rest.replace(/\/+$/, '')}`
	if (!APP_PATH.test(path) || path.split('/').includes('..')) return undefined
	return path
}

export {
	checkRunPath,
	activityPath,
	appLink,
	deepLinkPath,
	decisionPath,
	docPath,
	homePath,
	interviewPath,
	journalEntryPath,
	knowledgePath,
	logPath,
	planPath,
	PROJECT_SECTIONS,
	projectPath,
	searchPath,
	sessionPath,
	settingsPath,
	ticketFullPath,
	ticketLink,
	ticketPath,
	WORKSPACE_SECTIONS,
	workspacePath,
}
export type { ProjectSection, WorkspaceSection }
