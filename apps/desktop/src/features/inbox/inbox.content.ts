import { type Dictionary, insert, t } from 'intlayer'

const inboxContent = {
	key: 'inbox',
	content: {
		title: t({ en: 'Inbox' }),
		byProject: t({ en: 'By project' }),
		byKind: t({ en: 'By kind' }),
		markAllRead: t({ en: 'Mark all read' }),
		whatLandsHere: t({ en: 'What lands here' }),
		interview: t({ en: 'An interview with open questions' }),
		handoff: t({ en: 'A handoff on a ticket that is not done or cancelled' }),
		feedback: t({ en: 'An open feedback item' }),
		check: t({ en: 'A failed verify run (desktop only)' }),
		flag: t({ en: 'A stale, unverified or unattached record' }),
		empty: t({ en: 'Nothing waits on you.' }),
		emptyDetail: t({ en: 'Handoffs and open feedback land here. Read marks are local to this device.' }),
		readFailed: t({ en: 'Could not save the read status on this device. Try again.' }),
		loadFailed: t({ en: 'Could not load the inbox.' }),
		unread: t({ en: 'Unread' }),
		open: t({ en: 'Open' }),
		groups: t({ en: insert('{{name}}') }),
		hints: {
			move: t({ en: 'move' }),
			open: t({ en: 'open' }),
			read: t({ en: 'mark read' }),
		},
	},
} satisfies Dictionary

export default inboxContent
