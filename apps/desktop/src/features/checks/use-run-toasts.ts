import { toast } from '@journ/bloom-solid/toast'
import { type CheckRun, createFinishedRuns, summarizeRun } from '@thom/desktop-core/domain/check'
import { useNavigate } from '@solidjs/router'
import { useIntlayer } from 'solid-intlayer'
import { checkRunPath } from '_/app/route-paths'

const TOAST_MS = 8000

const TOASTS = {
	passed: toast.success,
	failed: toast.error,
	incomplete: toast.warning,
	cancelled: toast.message,
	error: toast.error,
	lost: toast.error,
} as const

const useRunToasts = () => {
	const content = useIntlayer('checks')
	const navigate = useNavigate()
	const finished = createFinishedRuns()

	const report = (run: CheckRun): string => {
		const { failed, passed, unfinished, skipped, notConfigured } = summarizeRun(run)
		const { counts } = content
		return [
			run.repo,
			...(failed.length > 0 ? [counts.failed({ names: failed.join(', ') }).value] : []),
			...(passed > 0 ? [counts.passed({ count: passed }).value] : []),
			...(unfinished > 0 ? [counts.unfinished({ count: unfinished }).value] : []),
			...(skipped > 0 ? [counts.skipped({ count: skipped }).value] : []),
			...(notConfigured > 0 ? [counts.notConfigured({ count: notConfigured }).value] : []),
		].join(' · ')
	}

	return (runs: readonly CheckRun[]) => {
		for (const run of finished(runs)) {
			if (run.status === 'running') continue
			const show = TOASTS[run.status]
			show(content.notices[run.status]({ title: run.goal || content.untitled.value }).value, {
				id: run.id,
				description: report(run),
				duration: TOAST_MS,
				action: { label: content.report.value, onClick: () => navigate(checkRunPath(run.id)) },
			})
		}
	}
}

export { useRunToasts }
