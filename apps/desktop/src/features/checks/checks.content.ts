import { type Dictionary, insert, t } from 'intlayer'

const checksContent = {
	key: 'checks',
	content: {
		title: t({ en: 'Checks' }),
		hint: t({ en: 'live from folio-verify' }),
		emptyTitle: t({ en: 'folio-verify is not installed' }),
		emptyDetail: t({
			en: 'Checks run by shelling out to folio-verify --format json. Put the binary on PATH, then run checks here.',
		}),
		noRuns: t({ en: 'No verify runs yet.' }),
		runs: t({ en: 'Runs' }),
		waiting: t({ en: 'Waiting for your decision' }),
		copyReview: t({ en: 'Copy the command that shows this review' }),
		copied: t({ en: 'Copied' }),
		loadFailed: t({ en: 'Could not load the checks.' }),
		run: t({ en: 'Run checks' }),
		running: t({ en: 'Running…' }),
		runFailed: t({ en: 'The verify run did not produce a report.' }),
		checks: t({ en: 'Measured checks' }),
		judgments: t({ en: 'Judgments' }),
		noJudgments: t({ en: 'No judgments recorded.' }),
		notConfigured: t({ en: insert('Not configured: {{names}}') }),
		skipped: t({ en: insert('Skipped: {{names}}') }),
		started: t({ en: insert('started {{age}}') }),
		output: t({ en: 'Output' }),
		untitled: t({ en: 'Verify run' }),
		report: t({ en: 'Report' }),
		notices: {
			passed: t({ en: insert('Verify passed: {{title}}') }),
			failed: t({ en: insert('Verify failed: {{title}}') }),
			incomplete: t({ en: insert('Verify incomplete: {{title}}') }),
			cancelled: t({ en: insert('Verify cancelled: {{title}}') }),
			error: t({ en: insert('Verify could not run a check: {{title}}') }),
			lost: t({ en: insert('Verify run ended early: {{title}}') }),
		},
		counts: {
			failed: t({ en: insert('Failed: {{names}}') }),
			passed: t({ en: insert('{{count}} passed') }),
			unfinished: t({ en: insert('{{count}} unfinished') }),
			skipped: t({ en: insert('{{count}} skipped') }),
			notConfigured: t({ en: insert('{{count}} not configured') }),
		},
		selectHint: t({ en: 'Select a run to read its checks.' }),
		statuses: {
			running: t({ en: 'Running' }),
			passed: t({ en: 'Passed' }),
			failed: t({ en: 'Failed' }),
			incomplete: t({ en: 'Incomplete' }),
			cancelled: t({ en: 'Cancelled' }),
			error: t({ en: 'Error' }),
			lost: t({ en: 'Lost' }),
		},
	},
} satisfies Dictionary

export default checksContent
