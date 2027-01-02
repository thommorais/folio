import { type Dictionary, insert, t } from 'intlayer'

const searchContent = {
	key: 'search',
	content: {
		placeholder: t({ en: 'Search or jump' }),
		emptyTitle: t({ en: 'Search the workspace' }),
		emptyDetail: t({ en: 'Tickets, plans, docs, journal entries, decisions and knowledge notes.' }),
		noResults: t({ en: 'No results.' }),
		searching: t({ en: 'Searching…' }),
		loadFailed: t({ en: 'Search failed.' }),
		results: t({ en: 'Results' }),
		actions: t({ en: 'Actions' }),
		goHome: t({ en: 'Go to Home' }),
		syncWorkspace: t({ en: 'Sync workspace' }),
		syncing: t({ en: 'Syncing workspace…' }),
		synced: t({ en: 'Workspace synced' }),
		syncFailed: t({ en: 'Sync failed' }),
		syncFailedDetail: t({ en: 'Run folio sync status in the workspace to see the Git status.' }),
		close: t({ en: 'Close' }),
		navigate: t({ en: 'Open' }),
		viewAll: t({ en: 'View all results' }),
		move: t({ en: 'Move' }),
		kinds: {
			ticket: t({ en: 'Tickets' }),
			plan: t({ en: 'Plans' }),
			decision: t({ en: 'Decisions' }),
			interview: t({ en: 'Interviews' }),
			feedback: t({ en: 'Feedback' }),
			journal: t({ en: 'Journal' }),
			doc: t({ en: 'Docs' }),
			log: t({ en: 'Logs' }),
			handoff: t({ en: 'Handoffs' }),
			resolution: t({ en: 'Resolutions' }),
			knowledge: t({ en: 'Knowledge' }),
		},
		shortcut: t({ en: insert('{{keys}}') }),
	},
} satisfies Dictionary

export default searchContent
