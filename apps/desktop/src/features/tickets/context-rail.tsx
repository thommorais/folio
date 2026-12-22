import type { Interview } from '@thom/desktop-core/domain/interview'
import { isDecisionTicket, isTerminal, type Ticket, ticketWindow } from '@thom/desktop-core/domain/ticket'
import { Check, CheckCheck, Hash, Link, Plus, Terminal } from 'lucide-static'
import { createSignal, For, type ParentProps, Show } from 'solid-js'
import type { TicketsError } from '@thom/desktop-core/ports/tickets'
import { useIntlayer } from 'solid-intlayer'
import { cn } from 'tailwind-variants'
import { interviewPath, ticketLink, ticketPath } from '_/app/route-paths'
import { Icon } from '_/components/icon'
import { StatusGlyph } from '_/components/records/status'
import { Button } from '_/components/ui/button'
import { createPanelWidth, ResizeHandle } from '_/components/ui/resizer'
import { useFocusParam } from './focus-param'

const RAIL_PANEL = { key: 'rail', min: 200, max: 420 } as const

type ContextRailProps = {
	readonly project: string
	readonly ticket: Ticket
	readonly parent?: Ticket
	readonly siblings: readonly Ticket[]
	readonly blockers: readonly Ticket[]
	readonly blocking: readonly Ticket[]
	readonly related: readonly Ticket[]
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
	const { focus } = useFocusParam()

	return (
		<ul class='flex flex-col'>
			<For each={props.tickets}>
				{ticket => (
					<li>
						<a
							href={ticketPath(props.project, ticket.slug, focus())}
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
							class='border-line text-fg min-h-20 border bg-transparent p-2 text-xs outline-none'
							value={answer()}
							onInput={event => setAnswer(event.currentTarget.value)}
						/>
						<textarea
							aria-label={content.answerDetail.value}
							placeholder={content.answerDetail.value}
							class='border-line text-fg min-h-16 border bg-transparent p-2 font-mono text-[11px] outline-none'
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

const ContextRail = (props: ContextRailProps) => {
	const content = useIntlayer('tickets')
	const panel = createPanelWidth(RAIL_PANEL)
	const hasRelations = () => props.blockers.length + props.blocking.length + props.related.length > 0
	const siblings = () => ticketWindow(props.siblings, props.ticket.id, SIBLING_RADIUS)

	return (
		<aside class='border-line bg-canvas relative flex h-full w-60 shrink-0 flex-col border-l' style={panel.style()}>
			<div class='flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto p-4'>
				<Block
					title={props.parent ? content.siblingsIn({ parent: props.parent.title }).value : content.rootSiblings.value}
				>
					<MoreLine count={siblings().hiddenBefore} />
					<TicketLinks project={props.project} tickets={siblings().tickets} current={props.ticket.id} />
					<MoreLine count={siblings().hiddenAfter} />
				</Block>
				<Block title={content.relations.value}>
					<Show when={hasRelations()} fallback={<p class='text-muted text-xs'>{content.noRelations.value}</p>}>
						<Show when={props.blockers.length > 0}>
							<h3 class='text-muted pt-1 text-[11px]'>{content.dependsOn.value}</h3>
							<TicketLinks project={props.project} tickets={props.blockers} />
						</Show>
						<Show when={props.blocking.length > 0}>
							<h3 class='text-muted pt-1 text-[11px]'>{content.blocks.value}</h3>
							<TicketLinks project={props.project} tickets={props.blocking} />
						</Show>
						<Show when={props.related.length > 0}>
							<h3 class='text-muted pt-1 text-[11px]'>{content.relatedTo.value}</h3>
							<TicketLinks project={props.project} tickets={props.related} />
						</Show>
					</Show>
					<Button tone='ghost' class='-ml-2.5 self-start' disabled title={content.viewSoon.value}>
						<Icon svg={Plus} />
						{content.addRelation.value}
					</Button>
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
