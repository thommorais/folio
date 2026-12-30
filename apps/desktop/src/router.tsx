import { createRouter, defineRoutes } from '@solidjs/router'
import { AppShell } from './components/shell/app-shell'
import { NotFoundPage } from './components/shell/placeholder-page'
import { ActivityPage } from './features/activity/page'
import { ChecksPage } from './features/checks/page'
import { DecisionsPage } from './features/decisions/page'
import { DocsPage } from './features/docs/page'
import { FeedbackPage } from './features/feedback/page'
import { HomePage } from './features/home/page'
import { InboxPage } from './features/inbox/page'
import { InterviewPage } from './features/interviews/page'
import { JournalPage } from './features/journal/page'
import { LogPage } from './features/logs/page'
import { KnowledgePage } from './features/knowledge/page'
import { MyWorkPage } from './features/my-work/page'
import { RecentPage } from './features/recent/page'
import { PlansPage } from './features/plans/page'
import { SearchPage } from './features/search/page'
import { SessionsPage } from './features/sessions/page'
import { SettingsPage } from './features/settings/page'
import { OverviewPage } from './features/project/page'
import { TicketFullPage } from './features/tickets/full-page'
import { TicketsPage } from './features/tickets/page'

type RouterOptions = Omit<Parameters<typeof createRouter>[0], 'routes'>

const routes = defineRoutes([
	{
		path: '/',
		component: AppShell,
		children: [
			{ path: '/', component: HomePage },
			{ path: '/search', component: SearchPage },
			{ path: '/knowledge/:note?', component: KnowledgePage },
			{ path: '/inbox', component: InboxPage },
			{ path: '/recent', component: RecentPage },
			{ path: '/my-work', component: MyWorkPage },
			{ path: '/checks', component: ChecksPage },
			{ path: '/projects/:project/tickets/:ticket/full', component: TicketFullPage },
			{ path: '/projects/:project/tickets/:ticket?', component: TicketsPage },
			{ path: '/projects/:project/plans/:plan?', component: PlansPage },
			{ path: '/projects/:project/docs/:entry?', component: DocsPage },
			{ path: '/projects/:project/activity', component: ActivityPage },
			{ path: '/projects/:project/logs/:entry', component: LogPage },
			{ path: '/projects/:project/journal/:entry?', component: JournalPage },
			{ path: '/projects/:project/interviews/:interview?', component: InterviewPage },
			{ path: '/projects/:project/decisions/:number?', component: DecisionsPage },
			{ path: '/projects/:project/feedback', component: FeedbackPage },
			{ path: '/projects/:project/sessions/:session?', component: SessionsPage },
			{ path: '/projects/:project/settings', component: SettingsPage },
			{ path: '/projects/:project', component: OverviewPage },
			{ path: '*404', component: NotFoundPage },
		],
	},
])

const createDesktopRouter = (options: RouterOptions = {}) => createRouter({ ...options, routes })

export { createDesktopRouter }
