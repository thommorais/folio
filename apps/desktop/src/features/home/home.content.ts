import { type Dictionary, insert, t } from 'intlayer'

const homeContent = {
	key: 'home',
	content: {
		title: t({ en: 'Home' }),
		needsYou: t({ en: 'Needs you' }),
		needsYouHint: t({ en: insert('{{count}} · from the Inbox') }),
		needsYouEmpty: t({ en: 'Nothing waits on you.' }),
		unread: t({ en: 'Unread' }),
		projects: t({ en: 'Projects' }),
		projectsHint: t({ en: 'one click to any project' }),
		projectsEmpty: t({ en: 'No projects yet.' }),
		inFlight: t({ en: insert('{{count}} in flight') }),
		lastActivity: t({ en: insert('last activity {{age}}') }),
		noActivity: t({ en: 'no activity yet' }),
		recent: t({ en: 'Recent across projects' }),
		recentHint: t({ en: 'derived from record timestamps' }),
		recentEmpty: t({ en: 'No records yet.' }),
		loadFailed: t({ en: 'Could not load Home.' }),
	},
} satisfies Dictionary

export default homeContent
