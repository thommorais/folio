import { type Dictionary, t } from 'intlayer'

const shortcutsContent = {
	key: 'shortcuts',
	content: {
		title: t({ en: 'Keyboard shortcuts' }),
		close: t({ en: 'Close' }),
		go: t({ en: 'Go' }),
		lists: t({ en: 'Lists and trees' }),
		writing: t({ en: 'Writing' }),
		palette: t({ en: 'Command palette' }),
		inbox: t({ en: 'Inbox' }),
		tickets: t({ en: 'Tickets' }),
		docs: t({ en: 'Docs' }),
		plans: t({ en: 'Plans' }),
		activity: t({ en: 'Activity' }),
		home: t({ en: 'Home' }),
		move: t({ en: 'Move between rows' }),
		fold: t({ en: 'Collapse or expand' }),
		up: t({ en: 'Up one level' }),
		note: t({ en: 'Edit the status note' }),
		closeOverlay: t({ en: 'Close an overlay' }),
		resize: t({ en: 'Resize a panel' }),
		resetWidth: t({ en: 'Reset a panel width' }),
		submit: t({ en: 'Save an inline edit' }),
		cancel: t({ en: 'Cancel an inline edit' }),
		openSheet: t({ en: 'This sheet' }),
	},
} satisfies Dictionary

export default shortcutsContent
