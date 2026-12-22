import { type Dictionary, insert, t } from 'intlayer'

const workContent = {
	key: 'my-work',
	content: {
		title: t({ en: 'My work' }),
		hint: t({ en: insert('assigned to {{name}}, across projects') }),
		byStatus: t({ en: 'By status' }),
		byProject: t({ en: 'By project' }),
		emptyTitle: t({ en: 'No tickets are assigned to you' }),
		emptyDetail: t({
			en: 'Tickets carry an assignee in the workspace files. None of them name you yet, so nothing lands here.',
		}),
		emptyHint: t({ en: 'folio ticket update <ticket> --project <project> --assignee <you>' }),
		noStatusNote: t({ en: 'no status note' }),
		loadFailed: t({ en: 'Could not load your work.' }),
		counts: t({
			en: insert(
				'Open {{open}} · In progress {{progress}} · Blocked {{blocked}} · Pending {{pending}} · Done {{done}}',
			),
		}),
	},
} satisfies Dictionary

export default workContent
