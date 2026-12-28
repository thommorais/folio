import { formatAge } from '@thom/desktop-core/domain/age'
import type { Decision, DecisionStatus } from '@thom/desktop-core/domain/decision'
import { useParams } from '@solidjs/router'
import { useDecision } from './use-decision'
import { untrack, createEffect, createMemo, createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { decisionPath, projectPath } from '_/app/route-paths'
import { Scales as Scale } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { Markdown } from '_/components/markdown/markdown'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { SelectHint } from '_/components/states/select-hint'
import { Gone } from '_/components/states/gone'
import { OptionSwitch } from '_/components/ui/option-switch'
import { useProjectData } from '_/features/project/use-project'

type Tab = 'proposed' | 'accepted' | 'retired' | 'rejected'

const WASH: Record<DecisionStatus, string> = {
	proposed: 'bg-dim text-fg',
	accepted: 'bg-wash-done text-text-done',
	rejected: 'bg-wash-blocked text-text-blocked',
	deprecated: 'bg-wash-cancelled text-muted',
	superseded: 'bg-wash-cancelled text-muted',
}

const DecisionBadge = (props: { readonly status: DecisionStatus }) => {
	const content = useIntlayer('decisions')

	return (
		<span class={`inline-flex items-center px-1.5 py-[2px] font-mono text-[11px]/4 ${WASH[props.status]}`}>
			{content.statuses[props.status].value}
		</span>
	)
}

const inTab = (decision: Decision, tab: Tab): boolean =>
	tab === 'retired' ? decision.status === 'deprecated' || decision.status === 'superseded' : decision.status === tab

const DecisionDetail = (props: {
	readonly decision: Decision
	readonly project: string
	readonly now: Date
	readonly onSaved: (project: string, decision: Decision) => void
}) => {
	const { versions, acting, error, act, revise, revising, reviseError, revised } = useDecision(
		untrack(() => props.project),
		untrack(() => props.decision.number),
		props.onSaved,
	)
	const [editing, setEditing] = createSignal(false)
	const [title, setTitle] = createSignal('')
	const [context, setContext] = createSignal('')
	const [chosen, setChosen] = createSignal('')
	const [outcome, setOutcome] = createSignal('')
	const [why, setWhy] = createSignal('')
	const startRevision = () => {
		setTitle(props.decision.title)
		setContext(props.decision.context)
		setChosen(props.decision.chosen)
		setOutcome(props.decision.outcome)
		setWhy(props.decision.why)
		setEditing(true)
	}
	createEffect(
		() => revised(),
		done => {
			if (done) setEditing(false)
		},
	)
	const saveRevision = () => {
		revise({
			title: title().trim(),
			context: context(),
			drivers: props.decision.drivers,
			options: props.decision.options,
			chosen: chosen(),
			outcome: outcome(),
			why: why(),
			positive: props.decision.positive,
			negative: props.decision.negative,
			links: props.decision.links,
		})
	}
	const content = useIntlayer('decisions')
	const decision = () => props.decision

	return (
		<section class='min-w-0 flex-1 overflow-y-auto'>
			<div class='mx-auto flex w-full max-w-180 flex-col gap-5 px-8 py-6'>
				<div class='flex flex-col gap-2'>
					<div class='flex flex-wrap items-center gap-2'>
						<span class='text-muted font-mono text-[13px]'>{decision().reference}</span>
						<DecisionBadge status={decision().status} />
						<span class='flex-1' />
						<Show when={decision().status === 'proposed'}>
							<button
								type='button'
								class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7 items-center rounded-[5px] border px-2 text-[12px] disabled:opacity-50'
								disabled={acting()}
								onClick={() => act('reject')}
							>
								{content.reject.value}
							</button>
							<button
								type='button'
								class='folio-primary inline-flex h-7 items-center px-2 text-[12px] hover:opacity-90 disabled:opacity-50'
								disabled={acting()}
								onClick={() => act('accept')}
							>
								{content.accept.value}
							</button>
						</Show>
						<button
							type='button'
							class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7 items-center rounded-[5px] border px-2 text-[12px]'
							onClick={() => startRevision()}
						>
							{content.revise.value}
						</button>
						<Show when={decision().status === 'accepted'}>
							<button
								type='button'
								class='border-line text-muted hover:text-fg inline-flex h-7 items-center border px-2 text-[12px] disabled:opacity-50'
								disabled={acting()}
								onClick={() => act('deprecate')}
							>
								{content.deprecate.value}
							</button>
						</Show>
					</div>
					<h2 class='text-strong text-[20px]/7 font-semibold text-balance select-text'>{decision().title}</h2>
					<Show when={error()}>
						{failure => (
							<p role='alert' class='text-red text-xs'>
								{content.actionErrors[failure()].value}
							</p>
						)}
					</Show>
					<div class='text-muted flex flex-wrap items-center gap-2 font-mono text-[11px]'>
						<span>{content.meta({ version: String(decision().version) }).value}</span>
						<span>·</span>
						<time datetime={decision().updatedAt.toISOString()}>
							{content.updated({ age: formatAge(decision().updatedAt, props.now) }).value}
						</time>
						<Show when={decision().createdBy}>
							{author => (
								<>
									<span>·</span>
									<span>{author()}</span>
								</>
							)}
						</Show>
					</div>
				</div>

				<Show when={editing()}>
					<div class='border-line flex flex-col gap-2 border p-3'>
						<input
							aria-label='Decision title'
							value={title()}
							class='border-field text-fg h-8 border bg-transparent px-2 text-[14px]'
							onInput={event => setTitle(event.currentTarget.value)}
						/>
						<textarea
							aria-label={content.context.value}
							rows={4}
							value={context()}
							class='border-field text-fg w-full resize-y border bg-transparent p-2 text-[13px]'
							onInput={event => setContext(event.currentTarget.value)}
						/>
						<input
							aria-label={content.chosen.value}
							value={chosen()}
							class='border-field text-fg h-8 border bg-transparent px-2 font-mono text-xs'
							onInput={event => setChosen(event.currentTarget.value)}
						/>
						<textarea
							aria-label={content.outcomeAndWhy.value}
							rows={4}
							value={outcome()}
							class='border-field text-fg w-full resize-y border bg-transparent p-2 text-[13px]'
							onInput={event => setOutcome(event.currentTarget.value)}
						/>
						<textarea
							aria-label={content.why.value}
							rows={3}
							value={why()}
							class='border-field text-fg w-full resize-y border bg-transparent p-2 text-[13px]'
							onInput={event => setWhy(event.currentTarget.value)}
						/>
						<Show when={reviseError()}>
							<p role='alert' class='text-red text-[11px]'>
								{content.reviseFailed.value}
							</p>
						</Show>
						<div class='flex gap-2'>
							<button
								type='button'
								disabled={revising()}
								class='folio-primary inline-flex h-7 items-center px-2 text-[12px] hover:opacity-90 disabled:opacity-50'
								onClick={() => saveRevision()}
							>
								{revising() ? content.saving.value : content.saveRevision.value}
							</button>
							<button type='button' class='text-muted h-7 px-2 text-[12px]' onClick={() => setEditing(false)}>
								{content.cancel.value}
							</button>
						</div>
					</div>
				</Show>

				<section>
					<h3 class='text-strong pb-1 text-[13px] font-medium'>{content.context.value}</h3>
					<Show when={decision().context} fallback={<p class='text-muted text-[13px]'>{content.emptySection.value}</p>}>
						{context => <Markdown source={context()} class='text-[15px]/[1.6]' />}
					</Show>
				</section>

				<Show when={decision().drivers.length > 0}>
					<section>
						<h3 class='text-strong pb-1 text-[13px] font-medium'>{content.drivers.value}</h3>
						<ul class='flex list-disc flex-col gap-1 pl-5 text-[13px]'>
							<For each={decision().drivers}>{driver => <li>{driver}</li>}</For>
						</ul>
					</section>
				</Show>

				<Show when={decision().options.length > 0}>
					<section>
						<h3 class='text-strong pb-2 text-[13px] font-medium'>{content.options.value}</h3>
						<div class='grid grid-cols-1 gap-2 xl:grid-cols-2'>
							<For each={decision().options}>
								{option => (
									<div
										class={`flex flex-col gap-1 border p-3 ${option.key === decision().chosen ? 'border-fg border-2' : 'border-line'}`}
									>
										<div class='flex items-center gap-2'>
											<span class='text-muted font-mono text-[11px] uppercase'>{option.key}</span>
											<span class='text-fg text-[13px]'>{option.text}</span>
											<Show when={option.key === decision().chosen}>
												<span class='text-faint ms-auto font-mono text-[10px]'>{content.chosen.value}</span>
											</Show>
										</div>
										<For each={option.pros}>{pro => <span class='text-muted font-mono text-[11px]'>+ {pro}</span>}</For>
										<For each={option.cons}>{con => <span class='text-muted font-mono text-[11px]'>− {con}</span>}</For>
									</div>
								)}
							</For>
						</div>
					</section>
				</Show>

				<section>
					<h3 class='text-strong pb-1 text-[13px] font-medium'>{content.outcomeAndWhy.value}</h3>
					<Show
						when={decision().outcome || decision().why}
						fallback={<p class='text-muted text-[13px]'>{content.emptySection.value}</p>}
					>
						<Markdown
							source={[decision().outcome, decision().why].filter(Boolean).join('\n\n')}
							class='text-[15px]/[1.6]'
						/>
					</Show>
				</section>

				<Show when={decision().positive.length > 0 || decision().negative.length > 0}>
					<section>
						<h3 class='text-strong pb-1 text-[13px] font-medium'>{content.consequences.value}</h3>
						<div class='grid grid-cols-2 gap-4'>
							<div>
								<h4 class='text-muted pb-1 text-[11px]'>{content.positive.value}</h4>
								<ul class='flex list-disc flex-col gap-1 pl-4 text-[13px]'>
									<For each={decision().positive}>{item => <li>{item}</li>}</For>
								</ul>
							</div>
							<div>
								<h4 class='text-muted pb-1 text-[11px]'>{content.negative.value}</h4>
								<ul class='flex list-disc flex-col gap-1 pl-4 text-[13px]'>
									<For each={decision().negative}>{item => <li>{item}</li>}</For>
								</ul>
							</div>
						</div>
					</section>
				</Show>

				<section>
					<h3 class='text-strong pb-1 text-[13px] font-medium'>{content.versions.value}</h3>
					<ul class='flex flex-col gap-1'>
						<For each={versions() ?? []}>
							{version => (
								<li class='text-muted flex items-center gap-2 font-mono text-[11px]'>
									<span>
										{
											content.version({
												version: String(version.version),
												author: version.createdBy || 'local',
												date: version.updatedAt.toISOString().slice(0, 10),
											}).value
										}
									</span>
									<span class='text-faint'>{content.statuses[version.status].value}</span>
								</li>
							)}
						</For>
						<li class='text-muted flex items-center gap-2 font-mono text-[11px]'>
							<span>
								{
									content.version({
										version: String(decision().version),
										author: decision().createdBy || 'local',
										date: decision().updatedAt.toISOString().slice(0, 10),
									}).value
								}
							</span>
							<span class='text-fg'>{content.currentVersion.value}</span>
						</li>
					</ul>
				</section>
			</div>
		</section>
	)
}

const DecisionsPage = () => {
	const content = useIntlayer('decisions')
	const params = useParams<{ readonly project: string; readonly number?: string }>()
	const { data, loading, failed, retry, send } = useProjectData(() => params.project, ['decisions'])
	const [tab, setTab] = createSignal<Tab>('proposed')
	const now = () => new Date()
	const decisions = () => data()?.decisions ?? []
	const selected = () => {
		if (!params.number) return undefined
		return decisions().find(decision => String(decision.number) === params.number || decision.slug === params.number)
	}
	const tabs = createMemo(
		() =>
			[
				{
					value: 'proposed',
					label: content.proposed.value,
					count: decisions().filter(decision => decision.status === 'proposed').length,
				},
				{
					value: 'accepted',
					label: content.accepted.value,
					count: decisions().filter(decision => decision.status === 'accepted').length,
				},
				{
					value: 'retired',
					label: content.retired.value,
					count: decisions().filter(decision => decision.status === 'deprecated' || decision.status === 'superseded')
						.length,
				},
				{
					value: 'rejected',
					label: content.rejected.value,
					count: decisions().filter(decision => decision.status === 'rejected').length,
				},
			] satisfies readonly { readonly value: Tab; readonly label: string; readonly count: number }[],
	)
	const visible = createMemo(() => decisions().filter(decision => inTab(decision, tab())))

	return (
		<div class='flex h-full'>
			<section class='bg-panel border-line flex h-full w-130 shrink-0 flex-col border-r'>
				<header
					data-tauri-drag-region
					class='border-line flex h-12 shrink-0 items-center border-b pr-3 pl-[calc(var(--shell-inset,0px)+1rem)]'
				>
					<h1 class='text-strong text-[15px] font-semibold'>{content.title.value}</h1>
				</header>
				<OptionSwitch options={tabs()} value={tab()} onChange={setTab} />
				<div class='min-h-0 flex-1 overflow-y-auto'>
					<Show when={!loading()} fallback={<RowSkeleton class='p-3' />}>
						<Show when={failed()}>
							<LoadError class='m-3' message={content.loadFailed.value} onRetry={retry} />
						</Show>
						<ul>
							<For
								each={visible()}
								fallback={
									decisions().length > 0 ? (
										<li class='text-muted px-3 py-3 text-[13px]'>{content.emptyTab.value}</li>
									) : (
										<li class='flex flex-col items-center gap-2 px-8 py-10 text-center'>
											<span class='border-line flex size-8 items-center justify-center border'>
												<Icon svg={Scale} class='text-muted size-4' />
											</span>
											<span class='text-fg text-[15px] font-medium'>{content.emptyTitle.value}</span>
											<p class='text-muted max-w-64 text-[13px] text-pretty'>{content.emptyDetail.value}</p>
											<code class='bg-dim text-muted mt-1 px-2 py-1 font-mono text-[12px]'>
												{content.emptyHint.value}
											</code>
										</li>
									)
								}
							>
								{decision => (
									<li class={`border-line border-b ${selected()?.id === decision.id ? 'bg-dim' : ''}`}>
										<a href={decisionPath(params.project, decision.number)} class='flex flex-col gap-1 px-3 py-2.5'>
											<span class='flex items-center gap-2'>
												<span class='text-muted shrink-0 font-mono text-[11px]'>{decision.reference}</span>
												<span class='text-fg min-w-0 flex-1 truncate text-[13px] font-medium'>{decision.title}</span>
												<DecisionBadge status={decision.status} />
											</span>
											<span class='text-faint font-mono text-[11px]'>
												{content.updated({ age: formatAge(decision.updatedAt, now()) }).value}
											</span>
										</a>
									</li>
								)}
							</For>
						</ul>
					</Show>
				</div>
			</section>
			<Show when={!failed()}>
				<Show when={!loading()} fallback={<RowSkeleton class='m-6 flex-1' rows={6} />}>
					<Show
						keyed
						when={selected()}
						fallback={
							<Show
								when={params.number}
								fallback={
									decisions().length > 0 ? (
										<SelectHint text={content.selectOne.value} />
									) : (
										<div class='flex min-w-0 flex-1 flex-col items-center justify-center gap-2 px-8 text-center'>
											<Icon svg={Scale} class='text-muted mb-1 size-5' />
											<p class='text-fg text-[15px] font-medium'>{content.emptyTitle.value}</p>
											<p class='text-muted max-w-72 text-[13px] text-pretty'>{content.emptyDetail.value}</p>
											<a
												href={projectPath(params.project, 'activity')}
												class='text-muted mt-1 font-mono text-[11px] hover:underline'
											>
												{content.emptyHint.value}
											</a>
										</div>
									)
								}
							>
								<Gone
									title={content.goneTitle.value}
									detail={content.goneDetail.value}
									backLabel={content.backToDecisions.value}
									backHref={decisionPath(params.project)}
								/>
							</Show>
						}
					>
						{decision => (
							<DecisionDetail
								decision={decision}
								project={params.project}
								now={now()}
								onSaved={(project, saved) => send({ type: 'DECISION_SAVED', project, decision: saved })}
							/>
						)}
					</Show>
				</Show>
			</Show>
		</div>
	)
}

export { DecisionsPage }
