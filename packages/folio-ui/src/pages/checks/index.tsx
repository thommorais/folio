import { Link } from '@tanstack/react-router'
import { checkCounts, runOutcome, runTitle, runWhere } from '@thom/folio-domain/core/domain/verify-run'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useRuns } from '@thom/folio-ui/app/use-runs'
import { EmptyState } from '@thom/folio-ui/components/empty-state'
import { StaggerItem } from '@thom/folio-ui/components/motion/stagger'
import { Heading } from '@thom/folio-ui/components/ui/heading'
import { RunBadge } from './run-badges'

const started = new Intl.DateTimeFormat('en', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })

const ChecksList = () => {
	const state = useRuns()

	const list = (() => {
		if (state.status === Status.Idle) return <p className='text-dim text-sm'>Checks show in the desktop app.</p>
		if (state.status === Status.Loading) return null
		if (state.status === Status.Failed) {
			return <p className='text-destructive text-sm'>Checks are not being received: {state.message}</p>
		}
		if (state.runs.length === 0)
			return <EmptyState message='No runs yet.' command='folio-verify --goal "what you built"' />

		return (
			<div className='border-border divide-border divide-y border'>
				{state.runs.map((run, index) => (
					<StaggerItem key={run.id} index={index}>
						<Link
							to='/checks/$run'
							params={{ run: run.id }}
							data-row
							className='hover:bg-accent/40 active:bg-accent/60 flex flex-col gap-1 px-4 py-3 transition-colors'
						>
							<span className='flex items-center gap-4'>
								<span className='min-w-0 flex-1 truncate text-sm'>{runTitle(run)}</span>
								<RunBadge outcome={runOutcome(run)} />
							</span>
							<span className='text-dimmer flex flex-wrap gap-x-3 text-xs'>
								<span>{runWhere(run)}</span>
								<span className='tabular-nums'>{started.format(run.startedAt)}</span>
								<span>{checkCounts(run)}</span>
							</span>
						</Link>
					</StaggerItem>
				))}
			</div>
		)
	})()

	return (
		<section className='space-y-6'>
			<header className='space-y-2'>
				<Heading>Checks</Heading>
				<p className='text-dim text-sm'>Runs of folio-verify on this machine, live while they run.</p>
			</header>
			{list}
		</section>
	)
}

export { ChecksList }
