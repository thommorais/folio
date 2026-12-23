import { type Dictionary, insert, t } from 'intlayer'

const searchPageContent = {
	key: 'search-page',
	content: {
		title: t({ en: 'Search' }),
		oneResult: t({ en: '1 result' }),
		hint: t({ en: insert('{{count}} results') }),
		placeholder: t({ en: 'Search the workspace' }),
		all: t({ en: 'All' }),
		tickets: t({ en: 'Tickets' }),
		plans: t({ en: 'Plans' }),
		docs: t({ en: 'Docs' }),
		journal: t({ en: 'Journal' }),
		decisions: t({ en: 'Decisions' }),
		knowledge: t({ en: 'Knowledge' }),
		emptyTitle: t({ en: 'Search the workspace' }),
		emptyDetail: t({ en: 'Tickets, plans, docs, journal entries, decisions and knowledge notes.' }),
		noResults: t({ en: 'No results match that search.' }),
		searching: t({ en: 'Searching…' }),
		loadFailed: t({ en: 'Search failed.' }),
		open: t({ en: 'Open' }),
	},
} satisfies Dictionary

export default searchPageContent
