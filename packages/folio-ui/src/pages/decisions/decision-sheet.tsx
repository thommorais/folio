import { Link } from '@tanstack/react-router'
import { ChevronDown } from 'lucide-react'
import { useState, type ReactNode } from 'react'
import { useContainer } from '@thom/folio-ui/app/container'
import { useDecision } from '@thom/folio-ui/app/use-decisions'
import { useCurrentUser } from '@thom/folio-ui/app/use-session'
import { LoadError } from '@thom/folio-ui/components/load-error'
import { Markdown } from '@thom/folio-ui/components/markdown'
import { Button } from '@thom/folio-ui/components/ui/button'
import { Sheet } from '@thom/folio-ui/components/ui/sheet'
import { focusOnMount } from '@thom/folio-ui/components/ui/focus-on-mount'
import { useScope } from '@thom/folio-ui/routing/use-scope'
import {
	canReviseDecision,
	DECISION_STATUS,
	type Decision,
	type DecisionAction,
	decisionActions,
	decisionActivity,
} from '@thom/folio-domain/core/domain/decision'
import { Status } from '@thom/folio-domain/lib/async-status'
import { ReviseForm } from './revise-form'
import { dateTime, DecisionStatusBadge, shortDate } from './status'

const ACTION_LABELS: Record<DecisionAction, string> = {
	[DECISION_STATUS.ACCEPTED]: 'Accept',
	[DECISION_STATUS.REJECTED]: 'Reject',
	[DECISION_STATUS.DEPRECATED]: 'Deprecate',
}

const Row = ({ label, children }: { readonly label: string; readonly children: ReactNode }) => (
	<div className='flex items-baseline justify-between gap-6 py-1.5 text-sm'>
		<dt className='text-dim'>{label}</dt>
		<dd className='min-w-0 truncate text-right'>{children}</dd>
	</div>
)

const Fold = ({
	title,
	open = true,
	children,
}: {
	readonly title: string
	readonly open?: boolean
	readonly children: ReactNode
}) => (
	<details open={open} className='group border-border border-t py-4'>
		<summary className='flex cursor-pointer list-none items-center justify-between text-sm font-medium [&::-webkit-details-marker]:hidden'>
			{title}
			<ChevronDown aria-hidden className='text-dim size-4 transition-transform group-open:rotate-180' />
		</summary>
		<div className='mt-3 space-y-3'>{children}</div>
	</details>
)

const Items = ({ items, prefix }: { readonly items: readonly string[]; readonly prefix: string }) => (
	<ul className='space-y-1.5 text-sm'>
		{items.map(item => (
			<li key={item} className='flex gap-2'>
				<span className='text-dimmer w-4 shrink-0'>{prefix}</span>
				<span>{item}</span>
			</li>
		))}
	</ul>
)

type ViewProps = {
	readonly decision: Decision
	readonly project: string
	readonly slug: string
	readonly refOf: (id: string | undefined) => Decision | undefined
	readonly nameOf: (id: string | undefined) => string
	readonly ticketSlugOf: (id: string | undefined) => string | undefined
	readonly activity: ReturnType<typeof decisionActivity>
	readonly onRevise: () => void
}

const DecisionView = ({ decision, project, slug, refOf, nameOf, ticketSlugOf, activity, onRevise }: ViewProps) => {
	const { decisions } = useContainer()
	const { client, domain } = useScope()
	const user = useCurrentUser()
	const [running, setRunning] = useState<DecisionAction>()
	const [confirming, setConfirming] = useState<DecisionAction>()
	const [error, setError] = useState<string>()
	const { content } = decision
	const actions = decisionActions(decision, user?.id)
	const revisable = canReviseDecision(decision)
	const ticket = ticketSlugOf(decision.issueId)

	const run = async (status: DecisionAction) => {
		setRunning(status)
		setError(undefined)
		const result = await decisions.setStatus(project, decision.number, status)
		setRunning(undefined)
		setConfirming(undefined)
		if (!result.success) setError(result.error.message)
	}

	const press = (action: DecisionAction) => {
		if (action === DECISION_STATUS.ACCEPTED) void run(action)
		else setConfirming(action)
	}

	const decisionLink = (target: Decision | undefined) =>
		target ? (
			<Link
				to='/$client/$domain/$slug/decisions/$number'
				params={{ client, domain, slug, number: String(target.number) }}
				className='underline underline-offset-2'
			>
				{target.ref}
			</Link>
		) : undefined

	const supersedes = decisionLink(refOf(decision.supersedes))
	const supersededBy = decisionLink(refOf(decision.supersededBy))

	return (
		<div className='flex h-full flex-col'>
			<div className='min-h-0 flex-1 space-y-6 overflow-y-auto pr-1'>
				<header className='space-y-4'>
					<div className='flex items-center justify-between'>
						<span className='text-dim font-mono text-xs'>{decision.ref}</span>
						<DecisionStatusBadge status={decision.status} />
					</div>
					<h2 className='font-serif text-2xl leading-tight'>{content.title}</h2>
					{confirming !== undefined && (
						<div className='space-y-2'>
							<p className='text-sm'>
								{ACTION_LABELS[confirming]} {decision.ref}? It cannot be undone.
							</p>
							<div className='grid grid-cols-2 gap-2'>
								<Button
									ref={focusOnMount}
									size='sm'
									tone='outline'
									disabled={running !== undefined}
									onClick={() => setConfirming(undefined)}
								>
									Keep
								</Button>
								<Button size='sm' tone='coral' pending={running === confirming} onClick={() => void run(confirming)}>
									{ACTION_LABELS[confirming]}
								</Button>
							</div>
						</div>
					)}
					{confirming === undefined && (actions.length > 0 || revisable) && (
						<div className='grid auto-cols-fr grid-flow-col gap-2'>
							{actions.map(action => (
								<Button
									key={action}
									size='sm'
									pending={running === action}
									disabled={running !== undefined && running !== action}
									{...(action === DECISION_STATUS.ACCEPTED ? {} : { tone: 'outline' as const })}
									onClick={() => press(action)}
								>
									{ACTION_LABELS[action]}
								</Button>
							))}
							{revisable && (
								<Button size='sm' tone='outline' onClick={onRevise}>
									Revise
								</Button>
							)}
						</div>
					)}
					{error && <p className='text-destructive text-xs'>{error}</p>}
				</header>

				<dl className='border-border border-t pt-3'>
					<Row label='Created by'>{nameOf(decision.createdBy)}</Row>
					<Row label='Proposed'>{shortDate.format(decision.createdAt)}</Row>
					{decision.decidedAt && <Row label='Decided'>{shortDate.format(decision.decidedAt)}</Row>}
					<Row label='Version'>v{decision.version}</Row>
					{supersedes && <Row label='Supersedes'>{supersedes}</Row>}
					{supersededBy && <Row label='Superseded by'>{supersededBy}</Row>}
					{ticket && (
						<Row label='From ticket'>
							<Link
								to='/$client/$domain/$slug/tickets/$ticket'
								params={{ client, domain, slug, ticket }}
								className='underline underline-offset-2'
							>
								{ticket}
							</Link>
						</Row>
					)}
				</dl>

				<div>
					<Fold title='Outcome'>
						<p className='text-sm'>
							{content.chosen ? (
								<>
									Chosen option: <strong className='font-medium'>{content.outcome}</strong>.
								</>
							) : (
								content.outcome
							)}
						</p>
						{content.why.trim() ? (
							<p className='text-dim text-sm'>{content.why.trim()}</p>
						) : (
							revisable && <p className='text-dimmer text-sm'>No reason yet. Revise to add one.</p>
						)}
					</Fold>

					{content.context.trim() && (
						<Fold title='Context'>
							<div className='text-sm'>
								<Markdown>{content.context}</Markdown>
							</div>
						</Fold>
					)}

					{content.drivers.length > 0 && (
						<Fold title='Decision drivers'>
							<Items items={content.drivers} prefix='·' />
						</Fold>
					)}

					{content.options.length > 0 && (
						<Fold title={`Considered options (${content.options.length})`} open={false}>
							<ul className='space-y-2'>
								{content.options.map(option => {
									const chosen = option.key === content.chosen
									return (
										<li key={option.key} className={`border p-3 ${chosen ? 'border-foreground' : 'border-border'}`}>
											<div className='flex items-center justify-between gap-3 text-sm'>
												<span>{option.text}</span>
												{chosen && <span className='text-dim text-xs'>Chosen</span>}
											</div>
											{(option.pros.length > 0 || option.cons.length > 0) && (
												<div className='mt-2 space-y-1 text-xs'>
													<Items items={option.pros} prefix='+' />
													<Items items={option.cons} prefix='−' />
												</div>
											)}
										</li>
									)
								})}
							</ul>
						</Fold>
					)}

					{(content.positive.length > 0 || content.negative.length > 0) && (
						<Fold title='Consequences'>
							<Items items={content.positive} prefix='+' />
							<Items items={content.negative} prefix='−' />
						</Fold>
					)}

					{content.links.length > 0 && (
						<Fold title='Links'>
							<ul className='space-y-1 text-sm'>
								{content.links.map(link => (
									<li key={link} className='truncate'>
										<a href={link} target='_blank' rel='noreferrer' className='underline underline-offset-2'>
											{link}
										</a>
									</li>
								))}
							</ul>
						</Fold>
					)}

					<Fold title='Activity'>
						<ol className='space-y-3'>
							{activity.map((entry, index) => (
								<li key={entry.version} className='relative flex items-baseline gap-3 text-sm'>
									<span
										aria-hidden
										className={`relative top-0.5 size-1.5 shrink-0 rounded-full ${index === activity.length - 1 ? 'bg-foreground' : 'bg-dimmer'}`}
									/>
									<span className='flex-1'>
										{entry.label} <span className='text-dim'>by {nameOf(entry.author)}</span>
									</span>
									<span className='text-dimmer text-xs tabular-nums'>{dateTime.format(entry.at)}</span>
								</li>
							))}
						</ol>
					</Fold>
				</div>
			</div>
		</div>
	)
}

type Props = {
	readonly project: string
	readonly slug: string
	readonly number: number | undefined
	readonly nameOf: (id: string | undefined) => string
	readonly ticketSlugOf: (id: string | undefined) => string | undefined
	readonly onClose: () => void
}

const SheetBody = ({
	project,
	slug,
	number,
	nameOf,
	ticketSlugOf,
}: Omit<Props, 'onClose'> & { readonly number: number }) => {
	const state = useDecision(project, number)
	const [revising, setRevising] = useState(false)

	if (state.status === Status.Loading) return null
	if (state.status === Status.Failed) return <LoadError message={state.message} />

	if (revising) return <ReviseForm decision={state.decision} project={project} onDone={() => setRevising(false)} />

	return (
		<DecisionView
			decision={state.decision}
			project={project}
			slug={slug}
			refOf={state.refOf}
			nameOf={nameOf}
			ticketSlugOf={ticketSlugOf}
			activity={decisionActivity(state.versions)}
			onRevise={() => setRevising(true)}
		/>
	)
}

const DecisionSheet = ({ project, slug, number, nameOf, ticketSlugOf, onClose }: Props) => (
	<Sheet.Root modal={false} open={number !== undefined} onOpenChange={open => !open && onClose()}>
		<Sheet.Content
			title='Decision'
			className='shadow-xl sm:max-w-lg'
			onInteractOutside={event => {
				if (event.target instanceof Element && event.target.closest('[data-row]')) event.preventDefault()
			}}
		>
			{number !== undefined && (
				<SheetBody
					key={number}
					project={project}
					slug={slug}
					number={number}
					nameOf={nameOf}
					ticketSlugOf={ticketSlugOf}
				/>
			)}
		</Sheet.Content>
	</Sheet.Root>
)

export { DecisionSheet }
