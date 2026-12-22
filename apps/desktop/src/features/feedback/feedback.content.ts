import { type Dictionary, insert, t } from 'intlayer'

const feedbackContent = {
	key: 'feedback',
	content: {
		title: t({ en: 'Feedback' }),
		open: t({ en: 'Open' }),
		resolved: t({ en: 'Resolved' }),
		dismissed: t({ en: 'Dismissed' }),
		oneItem: t({ en: '1 item' }),
		oneReply: t({ en: '1 reply' }),
		items: t({ en: insert('{{count}} items') }),
		replies: t({ en: insert('{{count}} replies') }),
		openTicket: t({ en: 'Open ticket' }),
		resolve: t({ en: 'Resolve' }),
		dismiss: t({ en: 'Dismiss' }),
		resolvedNotice: t({ en: 'Feedback resolved' }),
		dismissedNotice: t({ en: 'Feedback dismissed' }),
		actionFailed: t({ en: 'The item was not updated. Try again.' }),
		createTicket: t({ en: 'Create ticket' }),
		emptyStatus: t({ en: 'No feedback with this status.' }),
		emptyTitle: t({ en: 'No feedback captured' }),
		emptyDetail: t({
			en: 'Feedback is captured from the pages of a registered site. This project has no captured items.',
		}),
		loadFailed: t({ en: 'Could not load the feedback.' }),
		thread: t({ en: 'Thread' }),
		doc: t({ en: 'Doc' }),
	},
} satisfies Dictionary

export default feedbackContent
