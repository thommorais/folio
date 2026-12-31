import { type Dictionary, insert, t } from 'intlayer'

const sessionsContent = {
	key: 'sessions',
	content: {
		title: t({ en: 'Sessions' }),
		live: t({ en: 'Live' }),
		events: t({ en: insert('{{count}} events') }),
		noTicket: t({ en: 'No ticket' }),
		emptyTitle: t({ en: 'No sessions yet' }),
		emptyDetail: t({ en: 'Captured agent sessions of this project show here.' }),
		emptyHint: t({ en: 'folio capture import --project <project>' }),
		selectOne: t({ en: 'Select a session to read it.' }),
		loadFailed: t({ en: 'Could not load the sessions.' }),
		goneTitle: t({ en: 'This session does not exist' }),
		goneDetail: t({ en: 'It may have been deleted. Sessions still lists the others.' }),
		copyId: t({ en: 'Copy id' }),
		copied: t({ en: 'Copied' }),
		ticket: t({ en: 'Ticket' }),
		attach: t({ en: 'Attach' }),
		summarize: t({ en: 'Summarize to a log' }),
		summarized: t({ en: 'Log written on the ticket.' }),
		actionFailed: t({ en: 'The action did not work.' }),
		sidechain: t({ en: insert('Subagent, {{count}} steps') }),
		showMore: t({ en: insert('Show {{count}} more') }),
		noEvents: t({ en: 'This session holds metadata only.' }),
		rows: {
			message: t({ en: 'Message' }),
			thinking: t({ en: 'Thinking' }),
			call: t({ en: 'Tool' }),
			result: t({ en: 'Result' }),
			file: t({ en: 'File' }),
			snapshot: t({ en: 'Snapshot' }),
		},
		failed: t({ en: 'failed' }),
		capture: {
			live: t({ en: 'Live capture' }),
			imported: t({ en: 'Imported' }),
			handoff: t({ en: 'Handoff summary' }),
			none: t({ en: 'No transcript' }),
			unknown: t({ en: 'Unknown capture' }),
		},
	},
} satisfies Dictionary

export default sessionsContent
