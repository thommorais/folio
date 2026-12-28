import type { Interview } from '@thom/desktop-core/domain/interview'
import { isDecisionTicket, isTerminal, type Ticket, ticketWindow } from '@thom/desktop-core/domain/ticket'
import { createSignal, For, type ParentProps, Show } from 'solid-js'
import type { TicketsError } from '@thom/desktop-core/ports/tickets'
import { useIntlayer } from 'solid-intlayer'
import { cn } from 'tailwind-variants'
import { interviewPath, ticketLink } from '_/app/route-paths'
import { Check, Checks as CheckCheck, Hash, Link, Terminal } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { AuditTrail } from '_/components/records/audit'
import { StatusGlyph } from '_/components/records/status'
import { Button } from '_/components/ui/button'
import { createPanelWidth, ResizeHandle } from '_/components/ui/resizer'
import { useFocusParam } from './focus-param'
import { type Relate, Relations } from './relations'

const RAIL_PANEL = { key: 'rail', min: 200, max: 420 } as const

type ContextRailProps = {
	readonly project: string
	readonly ticket: Ticket
	readonly parent?: Ticket
	readonly siblings: readonly Ticket[]
	readonly tickets: readonly Ticket[]
	readonly onRelate: Relate
	readonly interviews: readonly Interview[]
	readonly onResolve: (answer: string, detail?: string) => Promise<TicketsError | undefined>
}

const Block = (props: ParentProps<{ readonly title: string }>) => (
	<section class='flex flex-col gap-1.5'>
		<h2 class='text-muted text-xs font-normal'>{props.title}</h2>
		{props.children}
	</section>
)

const TicketLinks = (props: {
	readonly project: string
	readonly tickets: readonly Ticket[]
	readonly current?: string
}) => {
	const { hrefOf } = useFocusParam()

	return (
		<ul class='flex flex-col'>
			<For each={props.tickets}>
				{ticket => (
					<li>
						<a
							href={hrefOf(props.project, ticket.slug)}
							aria-current={ticket.id === props.current ? 'true' : undefined}
							class={cn(
								'hover:bg-dim/60 flex items-center gap-2 px-1.5 py-1 text-xs',
								ticket.id === props.current && 'bg-dim',
								isTerminal(ticket.status) ? 'text-muted' : 'text-fg',
							)}
						>
							<StatusGlyph status={ticket.status} />
							<span class='truncate'>{ticket.title}</span>
						</a>
					</li>
				)}
			</For>
		</ul>
	)
}

const SIBLING_RADIUS = 3

const MoreLine = (props: { readonly count: number }) => {
	const content = useIntlayer('tickets')

	return (
		<Show when={props.count > 0}>
			<p class='text-muted px-1.5 py-1 font-mono text-[11px]'>
				{content.moreSiblings({ count: String(props.count) }).value}
			</p>
		</Show>
	)
}

const CopyRow = (props: {
	readonly icon: string
	readonly label: string
	readonly value: string
	readonly mono?: boolean
}) => {
	const content = useIntlayer('tickets')
	const [copied, setCopied] = createSignal(false)

	return (
		<button
			type='button'
			class='text-fg hover:bg-dim/60 flex w-full items-start gap-2 py-1 text-left text-xs'
			onClick={async () => {
				await navigator.clipboard.writeText(props.value)
				setCopied(true)
				setTimeout(() => setCopied(false), 1500)
			}}
		>
			<Icon svg={copied() ? Check : props.icon} class='text-muted mt-0.5 size-[13px]' />
			<span class='flex-1'>
				<span class={props.mono ? 'font-mono' : ''}>{props.label}</span>
				<Show when={props.mono}>
					<span class='text-muted font-mono break-words'> {props.value}</span>
				</Show>
			</span>
			<Show when={copied()}>
				<span role='status' class='text-muted font-mono text-[11px]'>
					{content.copied.value}
				</span>
			</Show>
		</button>
	)
}

const DecisionBlock = (props: {
	readonly resolution: string
	readonly onResolve: (answer: string, detail?: string) => Promise<TicketsError | undefined>
}) => {
	const content = useIntlayer('tickets')
	const [answering, setAnswering] = createSignal(false)
	const [answer, setAnswer] = createSignal('')
	const [detail, setDetail] = createSignal('')
	const [pending, setPending] = createSignal(false)
	const [error, setError] = createSignal<TicketsError>()

	const submit = async () => {
		const text = answer().trim()
		if (text === '') {
			setError('invalid')
			return
		}
		setPending(true)
		const failure = await props.onResolve(text, detail().trim() || undefined)
		setPending(false)
		if (failure) {
			setError(failure)
			return
		}
		setAnswering(false)
		setAnswer('')
		setDetail('')
	}

	return (
		<Block title={content.decisionTicket.value}>
			<Show
				when={props.resolution}
				fallback={
					<Show
						when={answering()}
						fallback={
							<>
								<p class='text-fg text-xs'>{content.decisionHint.value}</p>
								<Button tone='outline' class='self-start' onClick={() => setAnswering(true)}>
									<Icon svg={CheckCheck} />
									{content.recordAnswer.value}
								</Button>
							</>
						}
					>
						<textarea
							aria-label={content.answer.value}
							placeholder={content.answerPlaceholder.value}
							class='border-field text-fg min-h-20 border bg-transparent p-2 text-xs'
							value={answer()}
							onInput={event => setAnswer(event.currentTarget.value)}
						/>
						<textarea
							aria-label={content.answerDetail.value}
							placeholder={content.answerDetail.value}
							class='border-field text-fg min-h-16 border bg-transparent p-2 font-mono text-[11px]'
							value={detail()}
							onInput={event => setDetail(event.currentTarget.value)}
						/>
						<Show when={error()}>
							{failure => (
								<p role='alert' class='text-red text-[11px]'>
									{content.resolveErrors[failure()].value}
								</p>
							)}
						</Show>
						<div class='flex gap-1.5'>
							<Button tone='primary' disabled={pending()} onClick={() => void submit()}>
								{pending() ? content.resolving.value : content.saveAnswer.value}
							</Button>
							<Button tone='ghost' disabled={pending()} onClick={() => setAnswering(false)}>
								{content.keep.value}
							</Button>
						</div>
					</Show>
				}
			>
				<h3 class='text-muted text-[11px]'>{content.answer.value}</h3>
				<p class='text-fg text-xs select-text'>{props.resolution}</p>
			</Show>
		</Block>
	)
}

const History = (props: { readonly ticket: Ticket }) => {
	const content = useIntlayer('tickets')
	const records = useIntlayer('records')

	return (
		<Block title={content.history.value}>
			<AuditTrail
				rows={[
					{ label: records.audit.created.value, at: props.ticket.createdAt },
					{ label: records.audit.started.value, at: props.ticket.startedAt },
					{ label: records.audit.closed.value, at: props.ticket.closedAt },
					{ label: records.audit.updated.value, at: props.ticket.updatedAt, by: props.ticket.updatedBy },
					...(props.ticket.archived
						? [{ label: records.audit.archived.value, at: props.ticket.archivedAt, by: props.ticket.archivedBy }]
						: []),
				]}
			/>
		</Block>
	)
}

const ContextRail = (props: ContextRailProps) => {
	const content = useIntlayer('tickets')
	const panel = createPanelWidth(RAIL_PANEL)
	const siblings = () => ticketWindow(props.siblings, props.ticket.id, SIBLING_RADIUS)

	return (
		<aside class='border-line bg-panel relative flex h-full w-60 shrink-0 flex-col border-l' style={panel.style()}>
			<div class='flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto p-4'>
				<Block
					title={props.parent ? content.siblingsIn({ parent: props.parent.title }).value : content.rootSiblings.value}
				>
					<MoreLine count={siblings().hiddenBefore} />
					<TicketLinks project={props.project} tickets={siblings().tickets} current={props.ticket.id} />
					<MoreLine count={siblings().hiddenAfter} />
				</Block>
				<Block title={content.relations.value}>
					<Relations project={props.project} ticket={props.ticket} tickets={props.tickets} onRelate={props.onRelate} />
				</Block>
				<Show when={isDecisionTicket(props.ticket)}>
					<DecisionBlock resolution={props.ticket.resolution} onResolve={props.onResolve} />
				</Show>
				<Show when={props.interviews.length > 0}>
					<Block title={content.interviews.value}>
						<ul class='flex flex-col'>
							<For each={props.interviews}>
								{interview => (
									<li>
										<a
											href={interviewPath(props.project, interview.slug)}
											class='hover:bg-dim/60 flex items-center gap-2 px-1.5 py-1 text-xs'
										>
											<span class='text-fg min-w-0 flex-1 truncate'>{interview.topic}</span>
											<span class='text-muted font-mono text-[10px]'>
												{content.interviewStatuses[interview.status].value}
											</span>
										</a>
									</li>
								)}
							</For>
						</ul>
					</Block>
				</Show>
				<History ticket={props.ticket} />
				<Block title={content.copy.value}>
					<div class='flex flex-col'>
						<CopyRow icon={Link} label={content.link.value} value={ticketLink(props.project, props.ticket.slug)} />
						<CopyRow icon={Hash} label={content.slug.value} value={props.ticket.slug} mono />
						<CopyRow
							icon={Terminal}
							label={content.resumeCommand.value}
							value={`folio resume ${props.ticket.slug} --project ${props.project}`}
						/>
					</div>
				</Block>
			</div>
			<ResizeHandle edge='left' label={content.resizeRail.value} panel={panel} />
		</aside>
	)
}

export { ContextRail }
