import { type Dictionary, t } from 'intlayer'

const recentContent = {
	key: 'recent',
	content: {
		title: t({ en: 'Recent' }),
		hint: t({ en: 'across projects, newest first' }),
		empty: t({ en: 'No records yet.' }),
		loadFailed: t({ en: 'Could not load recent records.' }),
		open: t({ en: 'Open' }),
	},
} satisfies Dictionary

export default recentContent
