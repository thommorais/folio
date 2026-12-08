import { type Dictionary, t } from 'intlayer'

const activityContent = {
	key: 'activity',
	content: {
		title: t({ en: 'Activity' }),
		hint: t({ en: 'every record, newest first' }),
		all: t({ en: 'All' }),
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
