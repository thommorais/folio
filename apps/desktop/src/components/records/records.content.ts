import { type Dictionary, insert, t } from 'intlayer'

const recordsContent = {
	key: 'records',
	content: {
		statuses: {
			open: t({ en: 'Open' }),
			in_progress: t({ en: 'In progress' }),
			blocked: t({ en: 'Blocked' }),
			pending: t({ en: 'Pending' }),
			done: t({ en: 'Done' }),
			cancelled: t({ en: 'Cancelled' }),
		},
		priorities: {
			low: t({ en: 'low' }),
			medium: t({ en: 'medium' }),
			high: t({ en: 'high' }),
		},
		priorityLabel: t({ en: 'Priority' }),
		wayfinders: {
			map: t({ en: 'map' }),
			research: t({ en: 'research' }),
			prototype: t({ en: 'prototype' }),
			grilling: t({ en: 'grilling' }),
			task: t({ en: 'task' }),
		},
		kinds: {
			log: t({ en: 'Log' }),
			handoff: t({ en: 'Handoff' }),
			resolution: t({ en: 'Resolution' }),
			journal: t({ en: 'Journal' }),
			doc: t({ en: 'Doc' }),
			decision: t({ en: 'Decision' }),
			interview: t({ en: 'Interview' }),
			feedback: t({ en: 'Feedback' }),
			verify: t({ en: 'Check' }),
			flag: t({ en: 'Flag' }),
		},
		progress: t({ en: 'children done' }),
		audit: {
			created: t({ en: 'Created' }),
			started: t({ en: 'Started' }),
			closed: t({ en: 'Closed' }),
			updated: t({ en: 'Updated' }),
			archived: t({ en: 'Archived' }),
		},
		archivedTag: t({ en: 'archived' }),
		byActor: t({ en: insert('by {{actor}}') }),
	},
} satisfies Dictionary

export default recordsContent
