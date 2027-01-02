import { type Dictionary, t } from 'intlayer'

const settingsContent = {
	key: 'settings',
	content: {
		title: t({ en: 'Settings' }),
		general: t({ en: 'General' }),
		name: t({ en: 'Name' }),
		slug: t({ en: 'Slug' }),
		description: t({ en: 'Description' }),
		descriptionPlaceholder: t({ en: 'What this project is for.' }),
		save: t({ en: 'Save changes' }),
		saving: t({ en: 'Saving…' }),
		saved: t({ en: 'Saved' }),
		dangerZone: t({ en: 'Danger zone' }),
		archiveTitle: t({ en: 'Archive this project' }),
		archiveDetail: t({
			en: 'Archiving removes the project from Home and the sidebar. The files stay in the workspace and the CLI still sees them.',
		}),
		archive: t({ en: 'Archive project' }),
		confirmArchive: t({ en: 'Confirm archive' }),
		keep: t({ en: 'Keep' }),
		archiving: t({ en: 'Archiving…' }),
		errors: {
			invalid: t({ en: 'The name needs a letter or a digit.' }),
			'not-found': t({ en: 'This project no longer exists.' }),
			unavailable: t({ en: 'The change was not saved. Try again.' }),
		},
		goneTitle: t({ en: 'This project no longer exists' }),
		goneDetail: t({ en: 'It may have been archived or removed from the workspace.' }),
		backHome: t({ en: 'Back to Home' }),
	},
} satisfies Dictionary

export default settingsContent
