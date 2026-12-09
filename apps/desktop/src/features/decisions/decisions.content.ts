import { type Dictionary, insert, t } from 'intlayer'

const decisionsContent = {
	key: 'decisions',
	content: {
		title: t({ en: 'Decisions' }),
		proposed: t({ en: 'Proposed' }),
		accepted: t({ en: 'Accepted' }),
		retired: t({ en: 'Retired' }),
		rejected: t({ en: 'Rejected' }),
		emptyTitle: t({ en: 'No decisions recorded' }),
		emptyDetail: t({
			en: 'ADRs are proposed when an interview finishes. Accept, reject or supersede them here. Nobody writes one by hand.',
		}),
		emptyHint: t({ en: 'folio interview finish <ticket>' }),
		context: t({ en: 'Context' }),
		drivers: t({ en: 'Drivers' }),
		options: t({ en: 'Options' }),
		chosen: t({ en: 'chosen' }),
		pros: t({ en: 'Pros' }),
		cons: t({ en: 'Cons' }),
		outcomeAndWhy: t({ en: 'Outcome and why' }),
		consequences: t({ en: 'Consequences' }),
		positive: t({ en: 'Positive' }),
		negative: t({ en: 'Negative' }),
		versions: t({ en: 'Versions' }),
		version: t({ en: insert('v{{version}} · {{author}} · {{date}}') }),
		currentVersion: t({ en: 'current' }),
		emptySection: t({ en: 'Nothing recorded.' }),
		meta: t({ en: insert('version {{version}}') }),
		loadFailed: t({ en: 'Could not load the decisions.' }),
		goneTitle: t({ en: 'This decision no longer exists' }),
		goneDetail: t({ en: 'It may have been superseded or removed. The project still lists the other decisions.' }),
		backToDecisions: t({ en: 'Decisions' }),
		statuses: {
			proposed: t({ en: 'Proposed' }),
			accepted: t({ en: 'Accepted' }),
			rejected: t({ en: 'Rejected' }),
			deprecated: t({ en: 'Deprecated' }),
			superseded: t({ en: 'Superseded' }),
		},
		updated: t({ en: insert('updated {{age}}') }),
		accept: t({ en: 'Accept' }),
		reject: t({ en: 'Reject' }),
		deprecate: t({ en: 'Deprecate' }),
		actionErrors: {
			conflict: t({ en: 'This decision cannot move to that status.' }),
			'not-found': t({ en: 'This decision no longer exists.' }),
			unavailable: t({ en: 'The decision was not updated. Try again.' }),
		},
	},
} satisfies Dictionary

export default decisionsContent
