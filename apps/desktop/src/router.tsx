import { createRouter, defineRoutes, useParams } from '@solidjs/router'
import { useIntlayer } from 'solid-intlayer'
import type { ProjectSection, WorkspaceSection } from './app/route-paths'
import { AppShell } from './components/shell/app-shell'
import { NotFoundPage, PagePlaceholder } from './components/shell/placeholder-page'
import { useShell } from './components/shell/shell-context'
import { ActivityPage } from './features/activity/page'
import { ChecksPage } from './features/checks/page'
import { DecisionsPage } from './features/decisions/page'
import { DocsPage } from './features/docs/page'
import { HomePage } from './features/home/page'
import { InboxPage } from './features/inbox/page'
import { JournalPage } from './features/journal/page'
import { KnowledgePage } from './features/knowledge/page'
import { MyWorkPage } from './features/my-work/page'
import { PlansPage } from './features/plans/page'
import { OverviewPage } from './features/project/page'
import { TicketsPage } from './features/tickets/page'

type RouterOptions = Omit<Parameters<typeof createRouter>[0], 'routes'>

const ROUTE_PLACEHOLDERS: readonly WorkspaceSection[] = ['recent']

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
			...ROUTE_PLACEHOLDERS.map(section => ({
				path: `/${section}`,
				component: () => <WorkspacePlaceholder section={section} />,
			})),
			{ path: '/knowledge/:note?', component: KnowledgePage },
			{ path: '/inbox', component: InboxPage },
			{ path: '/my-work', component: MyWorkPage },
			{ path: '/checks', component: ChecksPage },
			{ path: '/projects/:project/tickets/:ticket?', component: TicketsPage },
			{ path: '/projects/:project/plans/:plan?', component: PlansPage },
			{ path: '/projects/:project/docs/:entry?', component: DocsPage },
			{ path: '/projects/:project/activity', component: ActivityPage },
			{ path: '/projects/:project/journal/:entry?', component: JournalPage },
			{ path: '/projects/:project/decisions/:number?', component: DecisionsPage },
			{ path: '/projects/:project/feedback', component: () => <ProjectPlaceholder section='feedback' /> },
			{ path: '/projects/:project', component: OverviewPage },
			{ path: '*404', component: NotFoundPage },
		],
	},
])

const createDesktopRouter = (options: RouterOptions = {}) => createRouter({ ...options, routes })

export { createDesktopRouter }
