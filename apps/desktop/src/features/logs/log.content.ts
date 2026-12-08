import { type Dictionary, t } from 'intlayer'

const logContent = {
	key: 'log',
	content: {
		activity: t({ en: 'Activity' }),
		log: t({ en: 'Log' }),
		author: t({ en: 'Recorded by' }),
		openTicket: t({ en: 'Open ticket' }),
		older: t({ en: 'Older on this ticket' }),
		newer: t({ en: 'Newer on this ticket' }),
		none: t({ en: 'none' }),
		loadFailed: t({ en: 'Could not load this record.' }),
		goneTitle: t({ en: 'This record no longer exists' }),
		goneDetail: t({ en: 'It may have been deleted. The project still lists the other records.' }),
		backToActivity: t({ en: 'Activity' }),
	},
} satisfies Dictionary

export default logContent
