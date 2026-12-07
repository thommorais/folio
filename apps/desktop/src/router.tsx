import { createRouter, defineRoutes, useParams } from '@solidjs/router'
import { useIntlayer } from 'solid-intlayer'
import { PROJECT_SECTIONS, type ProjectSection, WORKSPACE_SECTIONS, type WorkspaceSection } from './app/route-paths'
import { AppShell } from './components/shell/app-shell'
import { NotFoundPage, PagePlaceholder } from './components/shell/placeholder-page'
import { useShell } from './components/shell/shell-context'
import { HomePage } from './features/home/page'
import { TicketsPage } from './features/tickets/page'

type RouterOptions = Omit<Parameters<typeof createRouter>[0], 'routes'>

const WorkspacePlaceholder = (props: { readonly section: WorkspaceSection }) => {
	const content = useIntlayer('navigation')
	return <PagePlaceholder title={content.workspace[props.section].value} />
}

const ProjectPlaceholder = (props: { readonly section: ProjectSection }) => {
	const content = useIntlayer('navigation')
	const params = useParams<{ project: string }>()
	const shell = useShell()
	const name = () => shell.projects().find(project => project.slug === params.project)?.name ?? params.project

	return <PagePlaceholder title={`${name()} · ${content.sections[props.section].value}`} />
}

const routes = defineRoutes([
	{
		path: '/',
		component: AppShell,
		children: [
			{ path: '/', component: HomePage },
			...WORKSPACE_SECTIONS.map(section => ({
				path: `/${section}`,
				component: () => <WorkspacePlaceholder section={section} />,
			})),
			{ path: '/projects/:project/tickets/:ticket?', component: TicketsPage },
			{ path: '/projects/:project', component: () => <ProjectPlaceholder section='overview' /> },
			...PROJECT_SECTIONS.filter(section => section !== 'overview' && section !== 'tickets').map(section => ({
				path: `/projects/:project/${section}`,
				component: () => <ProjectPlaceholder section={section} />,
			})),
			{ path: '*404', component: NotFoundPage },
		],
	},
])

const createDesktopRouter = (options: RouterOptions = {}) => createRouter({ ...options, routes })

export { createDesktopRouter }
