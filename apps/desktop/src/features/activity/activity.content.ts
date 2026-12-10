import { type Dictionary, t } from 'intlayer'

const activityContent = {
	key: 'activity',
	content: {
		title: t({ en: 'Activity' }),
		hint: t({ en: 'every record, newest first' }),
		all: t({ en: 'All' }),
		ticketFilter: t({ en: 'Ticket' }),
		allTickets: t({ en: 'All tickets' }),
		sinceFilter: t({ en: 'Since' }),
		anyTime: t({ en: 'Any time' }),
		last24h: t({ en: 'Last 24 hours' }),
		last7d: t({ en: 'Last 7 days' }),
		last30d: t({ en: 'Last 30 days' }),
		logs: t({ en: 'Logs' }),
		handoffs: t({ en: 'Handoffs' }),
		resolutions: t({ en: 'Resolutions' }),
		journal: t({ en: 'Journal' }),
		docs: t({ en: 'Docs' }),
		decisions: t({ en: 'Decisions' }),
		empty: t({ en: 'Nothing here yet.' }),
		emptyFiltered: t({ en: 'No records of this kind.' }),
		loadFailed: t({ en: 'Could not load the activity.' }),
		today: t({ en: 'Today' }),
		yesterday: t({ en: 'Yesterday' }),
		open: t({ en: 'Open' }),
	},
} satisfies Dictionary

export default activityContent
