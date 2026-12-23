import { type Dictionary, insert, t } from 'intlayer'

const journalContent = {
	key: 'journal',
	content: {
		title: t({ en: 'Journal' }),
		newEntry: t({ en: 'New entry' }),
		filterTag: t({ en: 'Tag' }),
		allTags: t({ en: 'All tags' }),
		filterBranch: t({ en: 'Branch' }),
		allBranches: t({ en: 'All branches' }),
		hint: t({ en: 'the project narrative, newest first' }),
		empty: t({ en: 'No journal entries yet.' }),
		emptyHint: t({ en: 'Write one from the CLI: folio journal create "<title>" --project <project>' }),
		kind: t({ en: 'journal entry' }),
		onThisPage: t({ en: 'On this page' }),
		updated: t({ en: insert('updated {{age}}') }),
		underTicket: t({ en: insert('under ticket {{id}}') }),
		goneTitle: t({ en: 'This journal entry no longer exists' }),
		goneDetail: t({ en: 'It may have been deleted or renamed. The project still lists the other entries.' }),
		backToJournal: t({ en: 'Journal' }),
		loadFailed: t({ en: 'Could not load the journal.' }),
		date: t({ en: insert('{{date}}') }),
	},
} satisfies Dictionary

export default journalContent
