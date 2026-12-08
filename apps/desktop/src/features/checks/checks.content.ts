import { type Dictionary, t } from 'intlayer'

const checksContent = {
	key: 'checks',
	content: {
		title: t({ en: 'Checks' }),
		hint: t({ en: 'live from folio-verify' }),
		emptyTitle: t({ en: 'Checks run in the verify tool' }),
		emptyDetail: t({
			en: 'Verify runs arrive from folio-verify over the local socket. This build has no verify bridge, so there is nothing to list.',
		}),
		noRuns: t({ en: 'No verify runs yet.' }),
		loadFailed: t({ en: 'Could not load the checks.' }),
		statuses: {
			running: t({ en: 'Running' }),
			passed: t({ en: 'Passed' }),
			failed: t({ en: 'Failed' }),
			lost: t({ en: 'Lost' }),
		},
	},
} satisfies Dictionary

export default checksContent
