import { type Dictionary, insert, t } from 'intlayer'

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
		members: t({ en: 'Members' }),
		membersDetail: t({
			en: 'A local workspace has no member list. Everyone who can clone the Git repository can read it, and writes follow the files.',
		}),
		shareLinks: t({ en: 'Share links' }),
		shareLinksDetail: t({
			en: 'Public share links are not available in the local workspace. Git is how this project is shared today.',
		}),
		dangerZone: t({ en: 'Danger zone' }),
		sync: t({ en: 'Sync' }),
		syncDetail: t({
			en: 'The project is a Git repository. Pull, commit and push from here, or use the CLI for the same operation.',
		}),
		notRepo: t({ en: 'This folder is not a Git repository yet.' }),
		branch: t({ en: insert('branch {{branch}}') }),
		clean: t({ en: 'clean' }),
		dirty: t({ en: 'uncommitted changes' }),
		ahead: t({ en: insert('{{count}} ahead') }),
		behind: t({ en: insert('{{count}} behind') }),
		noUpstream: t({ en: 'no upstream' }),
		conflicts: t({ en: insert('{{count}} conflicts') }),
		initialize: t({ en: 'Initialize repository' }),
		pull: t({ en: 'Pull' }),
		push: t({ en: 'Push' }),
		commit: t({ en: 'Commit' }),
		commitMessage: t({ en: 'Commit message' }),
		commitPlaceholder: t({ en: 'Describe the workspace change' }),
		working: t({ en: 'Working…' }),
		syncFailed: t({ en: 'The Git operation failed. Check the repository and try again.' }),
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
		localAccount: t({ en: insert('Local account: {{name}}') }),
		goneTitle: t({ en: 'This project no longer exists' }),
		goneDetail: t({ en: 'It may have been archived or removed from the workspace.' }),
		backHome: t({ en: 'Back to Home' }),
	},
} satisfies Dictionary

export default settingsContent
