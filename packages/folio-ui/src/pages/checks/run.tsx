import { Link, useParams } from '@tanstack/react-router'
import { checkFacts, runDuration, runOutcome, runTitle, runWhere } from '@thom/folio-domain/core/domain/verify-run'
import type { RunJudgment, VerifyCheck } from '@thom/folio-domain/core/domain/verify-run'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useRuns } from '@thom/folio-ui/app/use-runs'
import { CodeBlock } from '@thom/folio-ui/components/markdown/code-block'
import { RecordGone } from '@thom/folio-ui/components/record/record-gone'
import { Badge } from '@thom/folio-ui/components/ui/badge'
import { Heading } from '@thom/folio-ui/components/ui/heading'
import { CheckBadge, RunBadge } from './run-badges'

const startedAt = (date: Date): string =>
	date.toLocaleString(undefined, {
		year: 'numeric',
		month: 'short',
		day: 'numeric',
		hour: '2-digit',
		minute: '2-digit',
	})

const CheckRow = ({ check }: { readonly check: VerifyCheck }) => (
	<div className='space-y-2 px-4 py-3'>
		<div className='flex items-center gap-4'>
			<span className='flex min-w-0 flex-1 items-center gap-2'>
				<CheckBadge state={check.state} />
				<span className='truncate text-sm'>{check.name}</span>
				{check.package !== '' && <span className='text-dimmer truncate font-mono text-xs'>{check.package}</span>}
			</span>
			<span className='text-dimmer text-xs tabular-nums'>{checkFacts(check).join(' · ')}</span>
		</div>
		{check.command !== '' && (
			<p className='flex flex-wrap gap-x-3 text-xs'>
				<span className='font-mono'>{check.command}</span>
				<span className='text-dimmer'>{check.source}</span>
			</p>
		)}
		{check.reason !== '' && <p className='text-dim text-xs'>{check.reason}</p>}
		{(check.state === 'fail' || check.state === 'unfinished') && check.output.trim() !== '' && (
			<CodeBlock code={check.output} language={undefined} />
		)}
	</div>
)

const Judgment = ({ judgment }: { readonly judgment: RunJudgment }) => (
	<div className='border-border space-y-2 border px-4 py-3'>
		<div className='flex items-center gap-2'>
			<Badge color='muted'>{judgment.kind}</Badge>
			{judgment.check !== '' && <span className='text-sm'>{judgment.check}</span>}
			{judgment.package !== '' && <span className='text-dimmer font-mono text-xs'>{judgment.package}</span>}
		</div>
		<p className='text-sm'>{judgment.verdict}</p>
		{judgment.lines.length > 0 && <CodeBlock code={judgment.lines.join('\n')} language={undefined} />}
		{judgment.evidence !== '' && <p className='text-dimmer text-xs'>{judgment.evidence}</p>}
	</div>
)

const Back = () => (
	<Link to='/checks' className='text-dimmer hover:text-foreground text-xs transition-colors'>
		← Checks
	</Link>
)

const CheckRun = () => {
	const { run: id } = useParams({ from: '/_authenticated/checks/$run' })
	const state = useRuns()

	if (state.status === Status.Idle || state.status === Status.Loading) return null
	if (state.status === Status.Failed) {
		return <p className='text-destructive text-sm'>Checks are not being received: {state.message}</p>
	}

	const run = state.runs.find(one => one.id === id)
	if (!run) {
		return (
			<RecordGone title=''>
				<Back />
			</RecordGone>
		)
	}

	const meta = [runWhere(run), startedAt(run.startedAt)]
	if (run.finishedAt) meta.push(runDuration(run.finishedAt.getTime() - run.startedAt.getTime()))

	return (
		<article className='space-y-8'>
			<header className='space-y-3'>
				<Back />
				<Heading>{runTitle(run)}</Heading>
				<div className='text-dimmer flex flex-wrap items-center gap-3 text-xs'>
					<RunBadge outcome={runOutcome(run)} />
					<span>{meta.join(' · ')}</span>
				</div>
			</header>

			<section className='space-y-2'>
				<h2 className='text-base font-medium'>Measured</h2>
				<div className='border-border divide-border divide-y border'>
					{run.checks.map(check => (
						<CheckRow key={`${check.package}/${check.name}`} check={check} />
					))}
				</div>
			</section>

			<section className='space-y-2'>
				<h2 className='text-base font-medium'>Judgment</h2>
				{run.judgments.length === 0 ? (
					<p className='text-dimmer text-sm'>No judgment in this run.</p>
				) : (
					run.judgments.map((judgment, index) => <Judgment key={index} judgment={judgment} />)
				)}
			</section>
		</article>
	)
}

export { CheckRun }
