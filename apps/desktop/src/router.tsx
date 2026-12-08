import { createRouter, defineRoutes } from '@solidjs/router'
import { useIntlayer } from 'solid-intlayer'
import type { WorkspaceSection } from './app/route-paths'
import { AppShell } from './components/shell/app-shell'
import { NotFoundPage, PagePlaceholder } from './components/shell/placeholder-page'
import { ActivityPage } from './features/activity/page'
import { ChecksPage } from './features/checks/page'
import { DecisionsPage } from './features/decisions/page'
import { DocsPage } from './features/docs/page'
import { FeedbackPage } from './features/feedback/page'
import { HomePage } from './features/home/page'
import { InboxPage } from './features/inbox/page'
import { InterviewPage } from './features/interviews/page'
import { JournalPage } from './features/journal/page'
import { KnowledgePage } from './features/knowledge/page'
import { MyWorkPage } from './features/my-work/page'
import { PlansPage } from './features/plans/page'
import { SearchPage } from './features/search/page'
import { SettingsPage } from './features/settings/page'
import { OverviewPage } from './features/project/page'
import { TicketsPage } from './features/tickets/page'

type RouterOptions = Omit<Parameters<typeof createRouter>[0], 'routes'>

const ROUTE_PLACEHOLDERS: readonly WorkspaceSection[] = ['recent']

const WorkspacePlaceholder = (props: { readonly section: WorkspaceSection }) => {
	const content = useIntlayer('navigation')
	return <PagePlaceholder title={content.workspace[props.section].value} />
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
			{ path: '/search', component: SearchPage },
			{ path: '/knowledge/:note?', component: KnowledgePage },
			{ path: '/inbox', component: InboxPage },
			{ path: '/my-work', component: MyWorkPage },
			{ path: '/checks', component: ChecksPage },
			{ path: '/projects/:project/tickets/:ticket?', component: TicketsPage },
			{ path: '/projects/:project/plans/:plan?', component: PlansPage },
			{ path: '/projects/:project/docs/:entry?', component: DocsPage },
			{ path: '/projects/:project/activity', component: ActivityPage },
			{ path: '/projects/:project/journal/:entry?', component: JournalPage },
			{ path: '/projects/:project/interviews/:interview?', component: InterviewPage },
			{ path: '/projects/:project/decisions/:number?', component: DecisionsPage },
			{ path: '/projects/:project/feedback', component: FeedbackPage },
			{ path: '/projects/:project/settings', component: SettingsPage },
			{ path: '/projects/:project', component: OverviewPage },
			{ path: '*404', component: NotFoundPage },
		],
	},
])

const createDesktopRouter = (options: RouterOptions = {}) => createRouter({ ...options, routes })

export { createDesktopRouter }
