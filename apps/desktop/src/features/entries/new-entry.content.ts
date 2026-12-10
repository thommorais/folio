import { type Dictionary, t } from 'intlayer'

const newEntryContent = {
	key: 'new-entry',
	content: {
		title: t({ en: 'Title' }),
		titlePlaceholder: t({ en: 'What is this about?' }),
		titleRequired: t({ en: 'Add a title first.' }),
		body: t({ en: 'Body' }),
		bodyPlaceholder: t({ en: 'Markdown. Leave it short and add more later.' }),
		tags: t({ en: 'Tags' }),
		tagsPlaceholder: t({ en: 'design, spike' }),
		submit: t({ en: 'Create' }),
		cancel: t({ en: 'Cancel' }),
		failed: t({ en: 'The entry was not created. Try again.' }),
	},
} satisfies Dictionary

export default newEntryContent
