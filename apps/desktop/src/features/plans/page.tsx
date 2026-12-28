import { formatAge } from '@thom/desktop-core/domain/age'
import { type Entry, entryHeadline } from '@thom/desktop-core/domain/entry'
import { type Plan, type PlanStatus } from '@thom/desktop-core/domain/plan'
import { type Progress, type Ticket } from '@thom/desktop-core/domain/ticket'
import { useNavigate, useParams } from '@solidjs/router'
import { createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { planPath, ticketPath } from '_/app/route-paths'
import { useContainer } from '_/app/container'
import { Plus } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { Markdown } from '_/components/markdown/markdown'
import { KindLabel } from '_/components/records/kind'
import { ProgressMeter } from '_/components/records/progress'
import { PriorityGlyph } from '_/components/records/priority'
import { StatusGlyph } from '_/components/records/status'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { SelectHint } from '_/components/states/select-hint'
import { Gone } from '_/components/states/gone'
import { useProjectData } from '_/features/project/use-project'

const WASH: Record<PlanStatus, string> = {
	draft: 'bg-dim text-fg',
	active: 'bg-wash-pending text-text-pending',
	done: 'bg-wash-done text-text-done',
	abandoned: 'bg-wash-cancelled text-muted',
}

const PlanBadge = (props: { readonly status: PlanStatus }) => {
	const content = useIntlayer('plans')

	return (
		<span
			class={`inline-flex items-center rounded-[4px] px-1.5 py-[2px] font-mono text-[11px]/4 ${WASH[props.status]}`}
		>
			{content.statuses[props.status].value}
		</span>
	)
}

const progressOf = (plan: Plan, tickets: readonly Ticket[]): Progress | undefined => {
	const steps = tickets.filter(ticket => ticket.planId === plan.id && ticket.status !== 'cancelled')
	if (steps.length === 0) return undefined
	return { done: steps.filter(ticket => ticket.status === 'done').length, total: steps.length }
}

const PlanForm = (props: {
	readonly project: string
	readonly tickets: readonly Ticket[]
	readonly onCreated: (plan: Plan) => void
	readonly onClose: () => void
}) => {
	const content = useIntlayer('plans')
	const { plans } = useContainer()
	const [title, setTitle] = createSignal('')
	const [goal, setGoal] = createSignal('')
	const [status, setStatus] = createSignal<'draft' | 'active' | 'done' | 'abandoned'>('active')
	const [ticket, setTicket] = createSignal('')
	const [pending, setPending] = createSignal(false)
	const [error, setError] = createSignal<'invalid' | 'not-found' | 'unavailable'>()

	const create = async () => {
		if (title().trim() === '') {
			setError('invalid')
			return
		}
		setPending(true)
		setError(undefined)
		const result = await plans.create(props.project, {
			title: title(),
			goal: goal(),
			status: status(),
			...(ticket() === '' ? {} : { ticket: ticket() }),
		})
		setPending(false)
		if (!result.success) {
			setError(result.error)
			return
		}
		props.onCreated(result.data)
	}

	return (
		<div class='border-line motion-safe:animate-folio-open flex shrink-0 flex-col gap-2 border-b p-3'>
			<input
				ref={element => queueMicrotask(() => element.focus())}
				aria-label={content.draftTitle.value}
				placeholder={content.draftTitle.value}
				value={title()}
				class='border-field text-fg h-7 border bg-transparent px-2 text-[13px]'
				onInput={event => setTitle(event.currentTarget.value)}
			/>
			<textarea
				aria-label={content.draftGoal.value}
				placeholder={content.draftGoal.value}
				value={goal()}
				class='border-field text-fg min-h-16 border bg-transparent p-2 text-[13px]'
				onInput={event => setGoal(event.currentTarget.value)}
			/>
			<div class='flex gap-2'>
				<select
					aria-label={content.draftStatus.value}
					class='border-field text-fg h-7 border bg-transparent px-1 text-[13px]'
					onChange={event => setStatus(event.currentTarget.value as 'draft' | 'active' | 'done' | 'abandoned')}
				>
					<For each={['draft', 'active', 'done', 'abandoned'] as const}>
						{value => (
							<option value={value} selected={value === status()}>
								{content.statuses[value].value}
							</option>
						)}
					</For>
				</select>
				<select
					aria-label={content.attachTo.value}
					class='border-field text-fg h-7 min-w-0 flex-1 border bg-transparent px-1 text-[13px]'
					onChange={event => setTicket(event.currentTarget.value)}
				>
					<option value=''>{content.underProject.value}</option>
					<For each={props.tickets}>{item => <option value={item.slug}>{item.title}</option>}</For>
				</select>
			</div>
			<Show when={error()}>
				{failure => (
					<p role='alert' class='text-red text-[11px]'>
						{content.createErrors[failure()].value}
					</p>
				)}
			</Show>
			<div class='flex gap-2'>
				<button
					type='button'
					class='folio-primary inline-flex h-7 items-center px-2 text-[12px] hover:opacity-90 disabled:opacity-50'
					disabled={pending()}
					onClick={() => void create()}
				>
					{pending() ? content.creating.value : content.create.value}
				</button>
				<button type='button' class='text-muted h-7 px-2 text-[12px]' onClick={() => props.onClose()}>
					{content.cancel.value}
				</button>
			</div>
		</div>
	)
}

const PlanList = (props: {
	readonly project: string
	readonly plans: readonly Plan[]
	readonly tickets: readonly Ticket[]
	readonly selected?: string
	readonly onCreate: (plan: Plan) => void
}) => {
	const content = useIntlayer('plans')
	const [creating, setCreating] = createSignal(false)

	return (
		<section class='bg-panel border-line flex h-full w-96 shrink-0 flex-col border-r'>
			<header
				data-tauri-drag-region
				class='border-line flex h-12 shrink-0 items-center border-b pr-3 pl-[calc(var(--shell-inset,0px)+1rem)]'
			>
				<span class='flex w-full items-center justify-between'>
					<h1 class='text-strong text-[15px] font-semibold'>{content.title.value}</h1>
					<button
						type='button'
						aria-expanded={creating() ? 'true' : 'false'}
						class='folio-primary inline-flex h-6 items-center gap-1 px-2 text-[12px] hover:opacity-90'
						onClick={() => setCreating(value => !value)}
					>
						<Icon svg={Plus} class='size-3' />
						{content.newPlan.value}
					</button>
				</span>
			</header>
			<Show when={creating()}>
				<PlanForm
					project={props.project}
					tickets={props.tickets}
					onCreated={plan => {
						setCreating(false)
						props.onCreate(plan)
					}}
					onClose={() => setCreating(false)}
				/>
			</Show>
			<div class='min-h-0 flex-1 overflow-y-auto'>
				<div class='bg-dim dark:bg-dim/50 flex h-8 items-center gap-1.5 px-3 text-[13px]'>
					{content.underProject.value}
					<span class='text-muted font-mono text-[11px]'>{String(props.plans.length)}</span>
				</div>
				<ul>
					<For each={props.plans} fallback={<li class='text-muted px-3 py-3 text-[13px]'>{content.empty.value}</li>}>
						{plan => (
							<li class={`border-line border-b ${props.selected === plan.slug ? 'bg-dim' : ''}`}>
								<a href={planPath(props.project, plan.slug)} class='flex flex-col gap-1 px-3 py-2.5'>
									<span class='flex items-center gap-2'>
										<span class='text-fg min-w-0 flex-1 truncate text-[13px] font-medium'>{plan.title}</span>
										<span class='text-muted font-mono text-[11px]'>{content.statuses[plan.status].value}</span>
										<Show when={progressOf(plan, props.tickets)}>
											{progress => <ProgressMeter progress={progress()} />}
										</Show>
									</span>
									<Show when={plan.goal}>
										<span class='text-muted line-clamp-2 text-xs text-pretty'>{plan.goal}</span>
									</Show>
								</a>
							</li>
						)}
					</For>
				</ul>
			</div>
		</section>
	)
}

const PlanDetail = (props: {
	readonly project: string
	readonly plan: Plan
	readonly tickets: readonly Ticket[]
	readonly entries: readonly Entry[]
	readonly now: Date
	readonly onUpdated: () => void
}) => {
	const content = useIntlayer('plans')
	const { plans, tickets } = useContainer()
	const navigate = useNavigate()
	const [editing, setEditing] = createSignal(false)
	const [title, setTitle] = createSignal('')
	const [goal, setGoal] = createSignal('')
	const [status, setStatus] = createSignal<PlanStatus>('active')
	const [pending, setPending] = createSignal(false)
	const [failed, setFailed] = createSignal(false)
	const [adding, setAdding] = createSignal(false)
	const [stepTitle, setStepTitle] = createSignal('')
	const [stepPending, setStepPending] = createSignal(false)
	const [stepFailed, setStepFailed] = createSignal(false)
	const addStep = async () => {
		if (stepTitle().trim() === '') return
		setStepPending(true)
		setStepFailed(false)
		const result = await tickets.create(props.project, {
			title: stepTitle().trim(),
			body: '',
			priority: 'medium',
			plan: props.plan.slug,
		})
		setStepPending(false)
		if (!result.success) {
			setStepFailed(true)
			return
		}
		setAdding(false)
		setStepTitle('')
		props.onUpdated()
		navigate(ticketPath(props.project, result.data.slug))
	}
	const start = () => {
		setTitle(props.plan.title)
		setGoal(props.plan.goal)
		setStatus(props.plan.status)
		setFailed(false)
		setEditing(true)
	}
	const save = async () => {
		setPending(true)
		setFailed(false)
		const result = await plans.update(props.project, props.plan.slug, {
			title: title().trim(),
			goal: goal(),
			status: status(),
		})
		setPending(false)
		if (!result.success) {
			setFailed(true)
			return
		}
		setEditing(false)
		props.onUpdated()
	}
	const steps = () => props.tickets.filter(ticket => ticket.planId === props.plan.id)
	const activity = () => props.entries.filter(entry => entry.planId === props.plan.id)
	const parent = () => props.tickets.find(ticket => ticket.id === props.plan.ticketId)

	return (
		<section class='min-w-0 flex-1 overflow-y-auto'>
			<div class='mx-auto flex w-full max-w-180 flex-col gap-5 px-8 py-6'>
				<div class='flex items-start gap-3'>
					<div class='flex min-w-0 flex-1 flex-col gap-2'>
						<div class='flex flex-wrap items-center gap-2'>
							<h2 class='text-strong text-[22px]/7 font-semibold'>{props.plan.title}</h2>
							<PlanBadge status={props.plan.status} />
						</div>
						<div class='text-muted flex flex-wrap items-center gap-2 font-mono text-[11px]'>
							<span class='border-edge border px-1 py-0.5'>{props.plan.slug}</span>
							<Show when={parent()} fallback={<span>{content.underProjectMeta.value}</span>}>
								{ticket => (
									<a href={ticketPath(props.project, ticket().slug)} class='hover:text-fg'>
										{content.underTicketMeta({ ticket: ticket().title }).value}
									</a>
								)}
							</Show>
							<span>·</span>
							<time datetime={props.plan.updatedAt.toISOString()}>
								{content.updated({ age: formatAge(props.plan.updatedAt, props.now) }).value}
							</time>
							<For each={props.plan.tags}>{tag => <span class='border-edge border px-1 py-0.5'>{tag}</span>}</For>
						</div>
					</div>
					<button
						type='button'
						class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7.5 items-center rounded-[5px] border px-2.5 text-[13px]'
						onClick={() => start()}
					>
						{content.edit.value}
					</button>
				</div>

				<Show when={editing()}>
					<div class='border-line flex flex-col gap-2 border p-3'>
						<input
							aria-label={content.draftTitle.value}
							value={title()}
							class='border-field text-fg h-8 border bg-transparent px-2 text-[14px]'
							onInput={event => setTitle(event.currentTarget.value)}
						/>
						<textarea
							aria-label={content.goal.value}
							rows={4}
							value={goal()}
							class='border-field text-fg w-full resize-y border bg-transparent p-2 text-[13px]'
							onInput={event => setGoal(event.currentTarget.value)}
						/>
						<select
							aria-label={content.statusLabel.value}
							value={status()}
							class='border-field text-fg h-8 border bg-transparent px-2 text-[13px]'
							onChange={event => setStatus(event.currentTarget.value as PlanStatus)}
						>
							<For each={['draft', 'active', 'done', 'abandoned'] as const}>
								{value => <option value={value}>{content.statuses[value].value}</option>}
							</For>
						</select>
						<Show when={failed()}>
							<p role='alert' class='text-red text-[11px]'>
								{content.editFailed.value}
							</p>
						</Show>
						<div class='flex gap-2'>
							<button
								type='button'
								disabled={pending()}
								class='folio-primary inline-flex h-7 items-center px-2 text-[12px] hover:opacity-90 disabled:opacity-50'
								onClick={() => void save()}
							>
								{pending() ? content.saving.value : content.save.value}
							</button>
							<button type='button' class='text-muted h-7 px-2 text-[12px]' onClick={() => setEditing(false)}>
								{content.cancel.value}
							</button>
						</div>
					</div>
				</Show>

				<section aria-labelledby='plan-goal'>
					<h3 id='plan-goal' class='text-muted pb-1 text-[11px] font-normal'>
						{content.goal.value}
					</h3>
					<Show when={props.plan.goal} fallback={<p class='text-muted text-[15px]'>{content.noGoal.value}</p>}>
						{goal => <Markdown source={goal()} class='text-[15px]/[1.6]' />}
					</Show>
				</section>

				<section aria-labelledby='plan-steps'>
					<div class='flex items-center gap-2 pb-2'>
						<h3 id='plan-steps' class='text-strong text-[13px] font-medium'>
							{content.steps.value}
						</h3>
						<Show when={progressOf(props.plan, props.tickets)}>
							{progress => <ProgressMeter progress={progress()} />}
						</Show>
						<span class='flex-1' />
						<button
							type='button'
							class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7 items-center rounded-[5px] border px-2 text-[12px]'
							onClick={() => setAdding(true)}
						>
							{content.addStep.value}
						</button>
					</div>
					<Show when={adding()}>
						<div class='border-line mb-2 flex flex-col gap-2 border p-2'>
							<input
								aria-label={content.stepTitle.value}
								value={stepTitle()}
								placeholder={content.stepPlaceholder.value}
								class='border-field text-fg h-8 border bg-transparent px-2 text-[13px]'
								onInput={event => setStepTitle(event.currentTarget.value)}
							/>
							<Show when={stepFailed()}>
								<p role='alert' class='text-red text-[11px]'>
									{content.stepFailed.value}
								</p>
							</Show>
							<div class='flex gap-2'>
								<button
									type='button'
									disabled={stepPending()}
									class='folio-primary inline-flex h-7 items-center px-2 text-[12px] hover:opacity-90 disabled:opacity-50'
									onClick={() => void addStep()}
								>
									{content.createStep.value}
								</button>
								<button type='button' class='text-muted h-7 px-2 text-[12px]' onClick={() => setAdding(false)}>
									{content.cancel.value}
								</button>
							</div>
						</div>
					</Show>
					<ul>
						<For each={steps()} fallback={<li class='text-muted py-2 text-[13px]'>{content.noSteps.value}</li>}>
							{step => (
								<li class='border-line flex h-[34px] items-center gap-2 border-b'>
									<PriorityGlyph priority={step.priority} />
									<StatusGlyph status={step.status} />
									<a href={ticketPath(props.project, step.slug)} class='text-fg min-w-0 flex-1 truncate text-[13px]'>
										{step.title}
									</a>
									<span class='text-muted truncate text-xs'>{step.note}</span>
								</li>
							)}
						</For>
					</ul>
				</section>

				<section aria-labelledby='plan-activity'>
					<h3 id='plan-activity' class='text-strong pb-2 text-[15px] font-medium'>
						{content.activity.value}
					</h3>
					<ul>
						<For each={activity()} fallback={<li class='text-muted text-[13px]'>{content.noActivity.value}</li>}>
							{entry => (
								<li class='border-line flex items-start gap-3 border-b py-2.5'>
									<KindLabel kind={entry.kind} class='h-5' />
									<span class='text-fg min-w-0 flex-1 text-[13px]/5'>{entryHeadline(entry)}</span>
									<span class='text-faint font-mono text-[11px]'>{formatAge(entry.createdAt, props.now)}</span>
								</li>
							)}
						</For>
					</ul>
				</section>
			</div>
		</section>
	)
}

const PlansPage = () => {
	const content = useIntlayer('plans')
	const params = useParams<{ readonly project: string; readonly plan?: string }>()
	const navigate = useNavigate()
	const { data, loading, failed, retry } = useProjectData(() => params.project, ['plans', 'tickets', 'entries'])
	const plans = () => data()?.plans ?? []
	const selected = () =>
		params.plan ? plans().find(plan => plan.slug === params.plan || plan.id === params.plan) : undefined

	return (
		<div class='flex h-full'>
			<PlanList
				project={params.project}
				plans={plans()}
				tickets={data()?.tickets ?? []}
				selected={selected()?.slug ?? params.plan}
				onCreate={plan => {
					retry()
					navigate(planPath(params.project, plan.slug))
				}}
			/>
			<Show when={failed()}>
				<div class='flex-1 p-6'>
					<LoadError message={content.loadFailed.value} onRetry={retry} />
				</div>
			</Show>
			<Show when={!failed()}>
				<Show when={!loading()} fallback={<RowSkeleton class='m-6 flex-1' rows={5} />}>
					<Show
						when={selected()}
						fallback={
							<Show
								when={params.plan}
								fallback={<SelectHint text={plans().length > 0 ? content.selectOne.value : content.emptyHint.value} />}
							>
								<Gone
									title={content.goneTitle.value}
									detail={content.goneDetail.value}
									backLabel={content.backToPlans.value}
									backHref={planPath(params.project)}
								/>
							</Show>
						}
					>
						{plan => (
							<PlanDetail
								project={params.project}
								plan={plan()}
								tickets={data()?.tickets ?? []}
								entries={data()?.entries ?? []}
								now={new Date()}
								onUpdated={retry}
							/>
						)}
					</Show>
				</Show>
			</Show>
		</div>
	)
}

export { PlansPage }
