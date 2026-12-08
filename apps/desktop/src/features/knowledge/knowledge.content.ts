import { type Dictionary, insert, t } from 'intlayer'

const knowledgeContent = {
	key: 'knowledge',
	content: {
		title: t({ en: 'Knowledge' }),
		hint: t({ en: 'Available in every project' }),
		search: t({ en: 'Search notes, #tag' }),
		emptyTitle: t({ en: 'No notes yet' }),
		emptyDetail: t({
			en: 'Notes are global: a fix learned in one project is found from every other. Bug writeups keep the symptom, the verbatim errors, the cause and the fix.',
		}),
		emptyHint: t({ en: 'folio knowledge write "<title>"' }),
		snippet: t({ en: 'Snippet' }),
		bugWriteup: t({ en: 'Bug writeup' }),
		symptom: t({ en: 'Symptom' }),
		errors: t({ en: 'Errors' }),
		cause: t({ en: 'Cause' }),
		fix: t({ en: 'Fix' }),
		verification: t({ en: 'Verification' }),
		source: t({ en: 'Source' }),
		updated: t({ en: insert('updated {{age}}') }),
		goneTitle: t({ en: 'This note no longer exists' }),
		goneDetail: t({ en: 'It may have been deleted or renamed. Knowledge still lists the other notes.' }),
		backToNotes: t({ en: 'Knowledge' }),
		loadFailed: t({ en: 'Could not load the notes.' }),
		count: t({ en: insert('{{count}} notes') }),
		body: t({ en: 'Body' }),
	},
} satisfies Dictionary

export default knowledgeContent
