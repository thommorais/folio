import type { InboxItem } from '@thom/desktop-core/domain/activity'
import type { InboxPort } from '@thom/desktop-core/ports/inbox'
import { ok } from '@thom/safe-return'
import { hoursBefore } from './clock'

const DEMO_INBOX: readonly InboxItem[] = [
	{
		id: 'handoff-pagination',
		kind: 'handoff',
		title: 'Ticket with a handoff note',
		preview: 'Next: fix the pagination test, then open the PR.',
		projectName: 'Scenarios',
		at: hoursBefore(3),
		unread: true,
	},
	{
		id: 'log-real-maps',
		kind: 'log',
		title: 'How dense does the graph get',
		preview: 'Real maps in this workspace top out around 12 children.',
		projectName: 'folio',
		at: hoursBefore(2),
		unread: false,
	},
	{
		id: 'journal-search',
		kind: 'journal',
		title: 'Search repository landed, benchmarks pending',
		preview: '',
		projectName: 'folio',
		at: hoursBefore(6),
		unread: false,
	},
	{
		id: 'interview-how-dense',
		kind: 'interview',
		title: 'How dense does the graph get',
		preview: '2 open questions',
		projectName: 'folio',
		projectSlug: 'folio',
		href: '/projects/folio/interviews/how-dense',
		at: hoursBefore(2),
		unread: false,
	},
	{
		id: 'flag-stale-decision',
		kind: 'flag',
		title: 'Decision waiting for an answer',
		preview: 'proposed for more than 7 days',
		projectName: 'folio',
		projectSlug: 'folio',
		href: '/projects/folio/decisions',
		at: hoursBefore(1),
		unread: false,
	},
]

const createFixtureInbox = (items: readonly InboxItem[] = DEMO_INBOX): InboxPort => ({
	list: async () => ok(items),
})

export { createFixtureInbox, DEMO_INBOX }
