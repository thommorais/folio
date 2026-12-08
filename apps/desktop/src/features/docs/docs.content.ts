import { type Dictionary, insert, t } from 'intlayer'

const docsContent = {
	key: 'docs',
	content: {
		title: t({ en: 'Docs' }),
		hint: t({ en: 'project docs and the docs attached to tickets' }),
		search: t({ en: 'Search docs' }),
		projectDocs: t({ en: 'Project docs' }),
		underTickets: t({ en: 'Under tickets' }),
		empty: t({ en: 'No docs yet.' }),
		emptyHint: t({ en: 'Write one from the CLI: folio doc create "<title>" --project <project>' }),
		noTicketDocs: t({ en: 'No ticket has a doc yet. Open a ticket and attach one from the CLI.' }),
		noMatch: t({ en: 'No docs match that search.' }),
		goneTitle: t({ en: 'This doc no longer exists' }),
		goneDetail: t({ en: 'It may have been deleted or renamed. Its project still lists the other docs.' }),
		backToDocs: t({ en: 'Docs' }),
		kind: t({ en: 'project doc' }),
		onThisPage: t({ en: 'On this page' }),
		updated: t({ en: insert('updated {{age}}') }),
		underTicket: t({ en: insert('under ticket {{id}}') }),
		loadFailed: t({ en: 'Could not load the docs.' }),
		open: t({ en: 'Open doc' }),
		count: t({ en: insert('{{count}} docs') }),
		edit: t({ en: 'Edit' }),
		save: t({ en: 'Save' }),
		cancel: t({ en: 'Cancel' }),
		saving: t({ en: 'Saving…' }),
		saveFailed: t({ en: 'The doc was not saved. Try again.' }),
		editorLabel: t({ en: 'Doc body in markdown' }),
	},
} satisfies Dictionary

export default docsContent
