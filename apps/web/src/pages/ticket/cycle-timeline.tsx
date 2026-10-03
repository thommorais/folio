import { Link } from '@tanstack/react-router'
import { cn } from '@thom/libs/cn'
import { Badge } from '@thom/ui/badge'
import { useEntries } from '_/app/use-entries'
import { useIssues } from '_/app/use-issues'
import { Markdown } from '_/components/markdown'
import { ISSUE_KIND, type Issue } from '_/core/domain/issue'
import { mapLedger, planHold } from '_/core/domain/map-ledger'
import { useScope } from '_/routing/use-scope'
import type { Cycle } from '_/core/domain/cycle'
import { isResolved } from '_/core/domain/cycle'
import { cycleProgress, newestFirst } from '_/core/domain/cycle-progress'
import { Status } from '_/lib/async-status'
import { ENTRY_KIND } from '_/core/domain/entry'
import { Button } from '@thom/ui/button'
import { useState } from 'react'
import { Why } from '_/components/why'
import { AdvanceButton, ResolveForm, useAdvance } from './cycle-controls'

type Props = {
	readonly project: string
	readonly cycles: readonly Cycle[]
	readonly maps: readonly Issue[]
}

const CyclePlan = ({
	project,
	cycle,
	map,
}: {
	readonly project: string
	readonly cycle: Cycle
	readonly map: Issue
}) => {
	const { client, domain } = useScope()
	const children = useIssues(project, { kind: ISSUE_KIND.TICKET, parentId: map.id })

	if (children.status !== Status.Ready) return null

	const holding = planHold(cycle, children.issues)
	const { decided } = mapLedger(children.issues)

	return (
		<div className='max-w-xl space-y-2'>
			<Link
				to='/$client/$domain/$slug/tickets/$ticket'
				params={{ client, domain, slug: project, ticket: map.slug }}
				className='border-border hover:bg-accent/40 active:bg-accent/60 flex items-center gap-4 border px-4 py-2.5 transition-colors'
			>
				<span className='flex min-w-0 flex-1 flex-col'>
					<span className='text-dim text-xs'>Planned by</span>
					<span className='truncate text-sm'>{map.title}</span>
				</span>
				<span className='text-dim shrink-0 text-xs'>{decided.length} decided</span>
				{holding > 0 && <Badge color='neutral'>{holding} open, plan holds</Badge>}
			</Link>

			{decided.length > 0 && (
				<ul className='border-border space-y-1.5 border-l pl-4'>
					{decided.map(decision => (
						<li key={decision.id} className='text-sm'>
							<Link
								to='/$client/$domain/$slug/tickets/$ticket'
								params={{ client, domain, slug: project, ticket: decision.slug }}
								className='text-dim hover:text-foreground underline-offset-2 hover:underline'
							>
								{decision.title}
							</Link>
							{decision.resolution && <span>: {decision.resolution}</span>}
						</li>
					))}
				</ul>
			)}
		</div>
	)
}

type RailProps = {
	readonly cycle: Cycle
	readonly step?: ReturnType<typeof useAdvance>
}

const PhaseRail = ({ cycle, step }: RailProps) => (
	<ol className='flex items-center gap-1' aria-label={`Phase ${cycle.phase}`}>
		{cycleProgress(cycle).map((entry, index) => (
			<li key={entry.phase} className='flex items-center gap-1'>
				{index > 0 && <span className={cn('h-px w-3', entry.reached ? 'bg-foreground' : 'bg-border')} aria-hidden />}
				{step !== undefined && step.phase === entry.phase ? (
					<AdvanceButton step={step} />
				) : (
					<Badge
						color={entry.current ? 'active' : entry.reached ? 'neutral' : 'muted'}
						aria-current={entry.current ? 'step' : undefined}
					>
						{entry.phase}
					</Badge>
				)}
			</li>
		))}
	</ol>
)

const holdReason = (holding: number): string | undefined =>
	holding > 0 ? `${holding} open ${holding === 1 ? 'decision holds' : 'decisions hold'} the plan` : undefined

const OpenHeader = ({
	cycle,
	holding,
	resolving,
	onResolve,
}: {
	readonly cycle: Cycle
	readonly holding: number
	readonly resolving: boolean
	readonly onResolve: () => void
}) => {
	const held = holdReason(holding)
	const step = useAdvance(cycle, held)

	return (
		<div className='space-y-1.5'>
			<div className='flex flex-wrap items-center gap-x-3 gap-y-2'>
				<span className='text-dim font-mono text-xs'>cycle {cycle.ordinal}</span>
				<PhaseRail cycle={cycle} step={step} />
				<span className='text-dim text-xs'>open</span>
				{!resolving && (
					<span className='ml-auto'>
						<Why reason={held}>
							<Button variant='ghost' size='sm' disabled={held !== undefined} onClick={onResolve}>
								Resolve
							</Button>
						</Why>
					</span>
				)}
			</div>
			{held !== undefined && (
				<p className='text-dim text-xs'>
					{held}. Decide or rule them out on the map to continue.
				</p>
			)}
		</div>
	)
}

const HeldHeader = ({
	project,
	cycle,
	map,
	resolving,
	onResolve,
}: {
	readonly project: string
	readonly cycle: Cycle
	readonly map: Issue
	readonly resolving: boolean
	readonly onResolve: () => void
}) => {
	const children = useIssues(project, { kind: ISSUE_KIND.TICKET, parentId: map.id })
	const holding = children.status === Status.Ready ? planHold(cycle, children.issues) : 0

	return <OpenHeader cycle={cycle} holding={holding} resolving={resolving} onResolve={onResolve} />
}

// Work logs are stamped with the cycle that was open when they landed, so each
// round loads its own rather than the ticket's whole log being split up here.
const CycleBlock = ({
	project,
	cycle,
	maps,
}: {
	readonly project: string
	readonly cycle: Cycle
	readonly maps: readonly Issue[]
}) => {
	const logs = useEntries(project, { kind: ENTRY_KIND.LOG, cycleId: cycle.id })
	const [resolving, setResolving] = useState(false)
	const resolved = isResolved(cycle)
	const map = cycle.mapId === undefined ? undefined : maps.find(candidate => candidate.id === cycle.mapId)

	return (
		<li className='relative pl-6'>
			<span
				className={cn(
					'absolute top-1.5 left-0 size-2 border',
					resolved ? 'border-border bg-border' : 'border-foreground bg-background',
				)}
				aria-hidden
			/>

			<div className='space-y-3 pb-6'>
				{resolved ? (
					<div className='flex flex-wrap items-center gap-x-3 gap-y-2'>
						<span className='text-dim font-mono text-xs'>cycle {cycle.ordinal}</span>
						<PhaseRail cycle={cycle} />
					</div>
				) : map !== undefined ? (
					<HeldHeader project={project} cycle={cycle} map={map} resolving={resolving} onResolve={() => setResolving(true)} />
				) : (
					<OpenHeader cycle={cycle} holding={0} resolving={resolving} onResolve={() => setResolving(true)} />
				)}

				{resolving && <ResolveForm cycle={cycle} onDone={() => setResolving(false)} />}

				{map !== undefined && <CyclePlan project={project} cycle={cycle} map={map} />}

				{cycle.resolution && <Markdown>{cycle.resolution}</Markdown>}

				{logs.status === Status.Ready && logs.entries.length > 0 && (
					<ul className='border-border space-y-3 border-l pl-4'>
						{logs.entries.map(entry => (
							<li key={entry.id} className='space-y-1'>
								<Markdown>{entry.body}</Markdown>
								<p className='text-dimmer text-xs'>{entry.createdAt.toLocaleString()}</p>
							</li>
						))}
					</ul>
				)}
			</div>
		</li>
	)
}

const CycleTimeline = ({ project, cycles, maps }: Props) => {
	if (cycles.length === 0) return null

	return (
		// The rail sits behind the markers rather than between them, so a round
		// with a long work log does not break the line.
		<ol className='before:bg-border relative before:absolute before:top-2 before:bottom-4 before:left-[3px] before:w-px'>
			{newestFirst(cycles).map(cycle => (
				<CycleBlock key={cycle.id} project={project} cycle={cycle} maps={maps} />
			))}
		</ol>
	)
}

export { CycleTimeline }
