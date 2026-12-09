import { type Dictionary, insert, t } from 'intlayer'

const ticketFullContent = {
	key: 'ticket-full',
	content: {
		readOnly: t({ en: 'Read-only view' }),
		openInList: t({ en: 'Open in the list' }),
		backToTickets: t({ en: 'Tickets' }),
		properties: t({ en: 'Properties' }),
		status: t({ en: 'Status' }),
		priority: t({ en: 'Priority' }),
		size: t({ en: 'Size' }),
		assignee: t({ en: 'Assignee' }),
		due: t({ en: 'Due' }),
		tags: t({ en: 'Tags' }),
		external: t({ en: 'External' }),
		wayfinder: t({ en: 'Wayfinder' }),
		waitsOn: t({ en: 'Waits on' }),
		parent: t({ en: 'Parent' }),
		none: t({ en: 'none' }),
		unassigned: t({ en: 'unassigned' }),
		noBody: t({ en: 'No description.' }),
		resolution: t({ en: 'Resolution' }),
		loadFailed: t({ en: 'Could not load this ticket.' }),
		goneTitle: t({ en: 'This ticket no longer exists' }),
		goneDetail: t({ en: 'It may have been deleted. Its docs, logs and plans stay in the project.' }),
		note: t({ en: 'Status note' }),
		noNote: t({ en: 'No status note.' }),
		depth: t({ en: insert('depth {{depth}}') }),
	},
} satisfies Dictionary

export default ticketFullContent
