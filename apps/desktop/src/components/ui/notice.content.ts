import { type Dictionary, t } from 'intlayer'

const noticeContent = {
	key: 'notice',
	content: {
		undo: t({ en: 'Undo' }),
		close: t({ en: 'Close message' }),
		undoFailed: t({ en: 'The change was not undone. Try again.' }),
	},
} satisfies Dictionary

export default noticeContent
