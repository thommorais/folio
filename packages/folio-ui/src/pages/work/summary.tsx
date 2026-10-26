import { useMemo, useState } from 'react'
import { useEntries } from '@thom/folio-ui/app/use-entries'
import { useIssues } from '@thom/folio-ui/app/use-issues'
import { LoadError } from '@thom/folio-ui/components/load-error'
import { ISSUE_STATUS_LABELS } from '@thom/folio-ui/components/issue/status-labels'
import { AnimatedNumber } from '@thom/folio-ui/components/motion/animated-number'
import { ENTRY_KIND, type Entry } from '@thom/folio-domain/core/domain/entry'
import { ISSUE_STATUS, type Issue, type IssueStatus } from '@thom/folio-domain/core/domain/issue'
import {
	statusBreakdown,
	weeklyActivity,
	workTotals,
	type StatusCount,
	type WeekActivity,
} from '@thom/folio-domain/core/domain/work-summary'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useProjectRef } from '@thom/folio-ui/routing/use-project-ref'

const WINDOW_DAYS = 30
const WEEKS = 12

const ENTRY_KINDS = [ENTRY_KIND.LOG, ENTRY_KIND.RESOLUTION]

const BAR_TONE: Record<IssueStatus, string> = {
	[ISSUE_STATUS.OPEN]: 'bg-dim',
	[ISSUE_STATUS.IN_PROGRESS]: 'bg-amber-500',
	[ISSUE_STATUS.BLOCKED]: 'bg-destructive',
	[ISSUE_STATUS.PENDING]: 'bg-sky-500',
	[ISSUE_STATUS.DONE]: 'bg-indigo-500',
	[ISSUE_STATUS.CANCELLED]: 'bg-dimmer',
}

const plural = (count: number, word: string): string => `${count} ${word}${count === 1 ? '' : 's'}`

const shortDate = (date: Date): string => date.toLocaleDateString(undefined, { month: 'short', day: 'numeric' })

const StatCard = ({
	label,
	value,
	detail,
}: {
	readonly label: string
	readonly value: number
	readonly detail?: string
}) => (
	<div className='border-border flex min-h-[110px] flex-col justify-between border p-5'>
		<span className='text-dim text-xs'>{label}</span>
		<div className='mt-3 flex items-baseline gap-2'>
			<span className='text-xl font-medium tabular-nums'>
				<AnimatedNumber value={value} />
			</span>
			{detail !== undefined && <span className='text-dim text-xs'>{detail}</span>}
		</div>
	</div>
)

const ShippedChart = ({ weeks }: { readonly weeks: readonly WeekActivity[] }) => {
	const total = weeks.reduce((sum, week) => sum + week.done, 0)
	const average = total / weeks.length
	const peak = Math.max(1, ...weeks.map(week => week.done))

	return (
		<div className='border-border flex flex-col border p-6 lg:col-span-8'>
			<h3 className='text-dim text-sm'>Tickets done per week</h3>
			<p className='mt-1 text-3xl tabular-nums'>
				<AnimatedNumber value={average} format={{ maximumFractionDigits: 1 }} />
			</p>
			<div className='mt-2 flex items-center gap-4'>
				<span className='flex items-center gap-2'>
					<span className='bg-foreground size-2' />
					<span className='text-dim text-xs'>Weekly</span>
				</span>
				<span className='flex items-center gap-2'>
					<span className='border-dim w-4 border-t-2 border-dashed' />
					<span className='text-dim text-xs'>Average</span>
				</span>
			</div>

			<div className='relative mt-6 flex h-40 items-end gap-1.5'>
				<div
					aria-hidden
					className='border-dim pointer-events-none absolute inset-x-0 border-t border-dashed'
					style={{ bottom: `${(average / peak) * 100}%` }}
				/>
				{weeks.map(week => (
					<div
						key={week.start.getTime()}
						title={`Week of ${shortDate(week.start)}: ${plural(week.done, 'ticket')}, ${plural(week.points, 'point')}, ${plural(week.logs, 'log')}`}
						className='group flex h-full flex-1 items-end'
					>
						<div
							className='bg-foreground group-hover:bg-dim w-full transition-[height,background-color] duration-300'
							style={{ height: `${(week.done / peak) * 100}%`, minHeight: week.done > 0 ? 2 : 0 }}
						/>
					</div>
				))}
			</div>
			<div className='text-dimmer mt-2 flex justify-between text-[10px] tabular-nums'>
				<span>{shortDate(weeks[0]!.start)}</span>
				<span>This week</span>
			</div>
		</div>
	)
}

const StatusCard = ({ counts }: { readonly counts: readonly StatusCount[] }) => {
	const total = counts.reduce((sum, { count }) => sum + count, 0)

	return (
		<div className='border-border flex flex-col border p-6 lg:col-span-4'>
			<h3 className='text-dim text-sm'>Tickets by status</h3>
			<p className='mt-1 text-3xl tabular-nums'>
				<AnimatedNumber value={total} />
			</p>

			<div className='mt-6 flex h-2 gap-0.5'>
				{counts.map(({ status, count }) => (
					<div
						key={status}
						title={`${ISSUE_STATUS_LABELS[status]}: ${count}`}
						className={BAR_TONE[status]}
						style={{ flexGrow: count }}
					/>
				))}
			</div>

			<ul className='mt-6 space-y-2'>
				{counts.map(({ status, count }) => (
					<li key={status} className='flex items-center gap-2 text-xs'>
						<span className={`size-2 ${BAR_TONE[status]}`} />
						<span className='text-dim flex-1'>{ISSUE_STATUS_LABELS[status]}</span>
						<span className='tabular-nums'>{count}</span>
						<span className='text-dimmer w-10 text-right tabular-nums'>{Math.round((count / total) * 100)}%</span>
					</li>
				))}
			</ul>
		</div>
	)
}

const SummaryView = ({
	issues,
	entries,
}: {
	readonly issues: readonly Issue[]
	readonly entries: readonly Entry[]
}) => {
	const [now] = useState(() => new Date())

	const totals = useMemo(() => workTotals(issues, entries, now, WINDOW_DAYS), [issues, entries, now])
	const weeks = useMemo(() => weeklyActivity(issues, entries, now, WEEKS), [issues, entries, now])
	const counts = useMemo(() => statusBreakdown(issues), [issues])

	return (
		<section className='space-y-2'>
			<header className='text-dim text-xs tracking-widest uppercase'>Summary</header>

			<div className='grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4'>
				<StatCard
					label={`Done, last ${WINDOW_DAYS} days`}
					value={totals.done}
					detail={plural(totals.points, 'point')}
				/>
				<StatCard
					label='In progress'
					value={totals.inProgress}
					detail={totals.blocked > 0 ? `${totals.blocked} blocked` : undefined}
				/>
				<StatCard label='Open' value={totals.open} />
				<StatCard label={`Logs, last ${WINDOW_DAYS} days`} value={totals.logs} />
			</div>

			{issues.length > 0 && (
				<div className='grid grid-cols-1 gap-3 lg:grid-cols-12'>
					<ShippedChart weeks={weeks} />
					<StatusCard counts={counts} />
				</div>
			)}
		</section>
	)
}

const Summary = ({ slug }: { readonly slug: string }) => {
	const ref = useProjectRef(slug)
	const issues = useIssues(ref)
	const entries = useEntries(ref, { kinds: ENTRY_KINDS })

	if (issues.status === Status.Failed) return <LoadError message={issues.message} />
	if (entries.status === Status.Failed) return <LoadError message={entries.message} />
	if (issues.status !== Status.Ready || entries.status !== Status.Ready) return null

	return <SummaryView issues={issues.issues} entries={entries.entries} />
}

export { Summary }
