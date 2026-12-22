import { type Dictionary, t } from 'intlayer'

const navigationContent = {
	key: 'navigation',
	content: {
		main: t({ en: 'Main navigation' }),
		toggleSidebar: t({ en: 'Toggle sidebar' }),
		resizeSidebar: t({ en: 'Resize sidebar' }),
		back: t({ en: 'Back' }),
		forward: t({ en: 'Forward' }),
		switchWorkspace: t({ en: 'Switch workspace' }),
		search: t({ en: 'Search or jump' }),
		workspace: {
			inbox: t({ en: 'Inbox' }),
			'my-work': t({ en: 'My work' }),
			recent: t({ en: 'Recent' }),
			knowledge: t({ en: 'Knowledge' }),
			checks: t({ en: 'Checks' }),
		},
		projects: t({ en: 'Projects' }),
		addProject: t({ en: 'New project' }),
		projectSettings: t({ en: 'Project settings' }),
		newProject: {
			name: t({ en: 'Project name' }),
			placeholder: t({ en: 'Project name, then Enter' }),
			errors: {
				invalid: t({ en: 'The name needs a letter or a digit.' }),
				'not-found': t({ en: 'This project no longer exists.' }),
				unavailable: t({ en: 'The project was not created. Try again.' }),
			},
		},
		expandProject: t({ en: 'Show sections' }),
		collapseProject: t({ en: 'Hide sections' }),
		sections: {
			overview: t({ en: 'Overview' }),
			tickets: t({ en: 'Tickets' }),
			plans: t({ en: 'Plans' }),
			docs: t({ en: 'Docs' }),
			activity: t({ en: 'Activity' }),
			journal: t({ en: 'Journal' }),
			decisions: t({ en: 'Decisions' }),
			feedback: t({ en: 'Feedback' }),
		},
		unread: t({ en: 'unread' }),
		failed: t({ en: 'failed' }),
		waiting: t({ en: 'waiting' }),
		theme: {
			system: t({ en: 'Theme: system. Switch to light' }),
			light: t({ en: 'Theme: light. Switch to dark' }),
			dark: t({ en: 'Theme: dark. Switch to system' }),
		},
		soon: t({ en: 'This screen comes in a later slice.' }),
		notFound: t({ en: 'Page not found' }),
		notFoundText: t({ en: 'This address does not exist or has moved.' }),
		backHome: t({ en: 'Back to Home' }),
		loadFailed: t({ en: 'Could not load the workspace.' }),
		open: {
			title: t({ en: 'Open a workspace' }),
			description: t({ en: 'Choose a folder. If it has no workspace, you can create one there.' }),
			path: t({ en: 'Workspace folder' }),
			submit: t({ en: 'Open' }),
			choose: t({ en: 'Choose folder…' }),
			errors: {
				'not-found': t({ en: 'This folder does not exist.' }),
				'no-workspace': t({ en: 'This folder has no workspace.' }),
				'not-open': t({ en: 'The workspace did not open. Try again.' }),
				unavailable: t({ en: 'The workspace did not open. Try again.' }),
			},
		},
		create: {
			title: t({ en: 'Create a workspace' }),
			description: t({
				en: 'This folder has no folio workspace yet. folio adds folio.toml and two folders, projects and knowledge.',
			}),
			folder: t({ en: 'Folder' }),
			name: t({ en: 'Workspace name' }),
			submit: t({ en: 'Create workspace' }),
			other: t({ en: 'Choose another folder' }),
			errors: {
				'not-found': t({ en: 'This folder does not exist.' }),
				'no-workspace': t({ en: 'The workspace was not created. Try again.' }),
				'not-open': t({ en: 'The workspace was not created. Try again.' }),
				unavailable: t({ en: 'The workspace was not created. Check that you can write to this folder.' }),
			},
		},
	},
} satisfies Dictionary

export default navigationContent
