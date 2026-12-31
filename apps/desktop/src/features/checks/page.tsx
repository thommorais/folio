import { formatAge } from '@thom/desktop-core/domain/age'
import type { CheckResult, CheckRun, WaitingReview } from '@thom/desktop-core/domain/check'
import { useLocation, useSearchParams } from '@solidjs/router'
import { ok } from '@thom/safe-return'
import { createSignal, For, onSettled, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { fromPromise } from 'xstate'
import { useActor } from '_/app/actor/use-actor'
import { useDataRefresh } from '_/app/refresh'
import { useContainer } from '_/app/container'
import { Check, Copy, ShieldCheckThin as ShieldCheck } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { createHighlight } from '_/components/ui/highlight'
import { PageHeader } from '_/features/project/page-header'
import { checksMachine } from './checks.machine'

const TONE: Record<CheckRun['status'], string> = {
	running: 'text-amber',
	passed: 'text-muted',
	failed: 'text-red',
	incomplete: 'text-amber',
	cancelled: 'text-faint',
	error: 'text-red',
	lost: 'text-faint',
}

const RESULT_TONE: Record<CheckResult['status'], string> = {
	pass: 'text-muted',
	fail: 'text-red',
	running: 'text-amber',
	pending: 'text-muted',
	unfinished: 'text-amber',
	skipped: 'text-faint',
	not_configured: 'text-faint',
}

const reviewCommand = (review: WaitingReview): string =>
	`cd '${review.dir.replaceAll("'", String.raw`'\''`)}' && folio-review status ${review.id}`

const ReviewRow = (props: { readonly review: WaitingReview; readonly arrived: boolean }) => {
	const content = useIntlayer('checks')
	const [copied, setCopied] = createSignal(false)

	return (
		<li
			data-highlight={props.arrived ? 'arrive' : undefined}
			class='border-line flex items-start gap-2 border-b px-3 py-2.5'
		>
			<span class='bg-amber mt-1.5 size-2 shrink-0 rounded-full' />
			<span class='flex min-w-0 flex-1 flex-col'>
				<span class='text-fg truncate text-[13px]'>{props.review.goal || props.review.id}</span>
				<span class='text-muted truncate font-mono text-[11px]'>
					{props.review.repo} · {props.review.id} · {formatAge(props.review.at, new Date())}
				</span>
			</span>
			<button
				type='button'
				class='text-muted hover:text-fg hover:bg-dim shrink-0 p-1'
				aria-label={content.copyReview.value}
				title={reviewCommand(props.review)}
				onClick={async () => {
					await navigator.clipboard.writeText(reviewCommand(props.review))
					setCopied(true)
					setTimeout(() => setCopied(false), 1500)
				}}
			>
				<Icon svg={copied() ? Check : Copy} class='size-3.5' />
			</button>
			<Show when={copied()}>
				<span role='status' class='sr-only'>
					{content.copied.value}
				</span>
			</Show>
		</li>
	)
}

const RunRow = (props: {
	readonly run: CheckRun
	readonly selected: boolean
	readonly highlight?: 'arrive' | 'change'
	readonly onSelect: () => void
}) => {
	const content = useIntlayer('checks')
	const now = () => new Date()

	return (
		<li data-highlight={props.highlight} class={`border-line border-b ${props.selected ? 'bg-dim' : ''}`}>
			<button
				type='button'
				class='flex w-full items-start gap-2 px-3 py-2.5 text-left'
				onClick={() => props.onSelect()}
			>
				<Icon svg={ShieldCheck} class={`mt-0.5 size-4 shrink-0 ${TONE[props.run.status]}`} />
				<span class='flex min-w-0 flex-1 flex-col'>
					<span class='text-fg truncate text-[13px]'>{props.run.goal || content.untitled.value}</span>
					<span class='text-muted font-mono text-[11px]'>
						{props.run.repo} · {formatAge(props.run.startedAt, now())}
					</span>
				</span>
				<span class={`shrink-0 font-mono text-[11px] ${TONE[props.run.status]}`}>
					{content.statuses[props.run.status].value}
				</span>
			</button>
		</li>
	)
}

const ChecksPage = () => {
	const content = useIntlayer('checks')
	const container = useContainer()
	const [snapshot, send] = useActor(
		checksMachine.provide({
			actors: {
				load: fromPromise(async () => {
					if (container.checks === undefined) return ok({ runs: [], reviews: [] })
					const [runs, reviews] = await Promise.all([container.checks.list(), container.checks.reviews()])
					if (!runs.success) return runs
					if (!reviews.success) return reviews
					return ok({ runs: runs.data, reviews: reviews.data })
				}),
			},
		}),
	)
	const location = useLocation()
	const [, setSearch] = useSearchParams()
	const selectedId = () => new URLSearchParams(location.search).get('run')
	const selectRun = (run?: string) => setSearch({ run }, { replace: true })
	const [pending, setPending] = createSignal(false)
	const [runError, setRunError] = createSignal(false)
	const [available, setAvailable] = createSignal(false)
	const now = () => new Date()
	useDataRefresh(() => send({ type: 'RETRY' }))
	onSettled(() => container.checks?.watch(() => send({ type: 'RETRY' })))

	onSettled(() => {
		void (async () => {
			if (container.checks === undefined) return
			const result = await container.checks.available()
			setAvailable(result.success && result.data)
		})()
	})

	const runs = () => snapshot().context.data?.runs ?? []
	const reviews = () => snapshot().context.data?.reviews ?? []
	const outcome = (run: CheckRun) => `${run.id}:${run.status}`
	const arrivedRun = createHighlight(() => snapshot().context.data?.runs.map(run => run.id))
	const changedRun = createHighlight(() => snapshot().context.data?.runs.map(outcome))
	const arrivedReview = createHighlight(() => snapshot().context.data?.reviews.map(review => review.id))
	const highlightOf = (run: CheckRun) =>
		arrivedRun(run.id) ? 'arrive' : changedRun(outcome(run)) ? 'change' : undefined
	const selected = () => runs().find(run => run.id === selectedId()) ?? runs()[0]
	const runChecks = async () => {
		if (container.checks === undefined) return
		setPending(true)
		setRunError(false)
		selectRun()
		const result = await container.checks.run()
		setPending(false)
		if (!result.success) {
			setRunError(true)
			return
		}
		send({ type: 'RETRY' })
	}

	return (
		<div class='flex h-full flex-col'>
			<PageHeader
				title={content.title.value}
				hint={content.hint.value}
				actions={
					<Show when={container.checks}>
						<button
							type='button'
							class='folio-primary inline-flex h-7.5 items-center gap-1.5 px-2.5 text-[13px] hover:opacity-90 disabled:opacity-50'
							disabled={pending() || !available()}
							title={available() ? undefined : content.emptyTitle.value}
							onClick={() => void runChecks()}
						>
							<Icon svg={ShieldCheck} />
							{pending() ? content.running.value : content.run.value}
						</button>
					</Show>
				}
			/>
			<Show when={container.checks === undefined}>
				<div class='flex flex-col items-start gap-2 px-8 pt-10'>
					<Icon svg={ShieldCheck} class='text-muted size-5' />
					<h2 class='text-strong text-[15px] font-semibold'>{content.emptyTitle.value}</h2>
					<p class='text-muted max-w-96 text-[13px] text-pretty'>{content.emptyDetail.value}</p>
				</div>
			</Show>
			<Show when={container.checks !== undefined}>
				<Show when={snapshot().matches('failed')}>
					<LoadError class='m-5' message={content.loadFailed.value} onRetry={() => send({ type: 'RETRY' })} />
				</Show>
				<Show
					when={!snapshot().matches('loading') || snapshot().context.data !== undefined}
					fallback={<RowSkeleton class='p-5' rows={4} />}
				>
					<Show when={runError()}>
						<p role='alert' class='text-red px-4 pt-3 text-xs'>
							{content.runFailed.value}
						</p>
					</Show>
					<div class='flex min-h-0 flex-1'>
						<section class='bg-panel border-line flex w-90 shrink-0 flex-col overflow-y-auto border-r'>
							<Show when={reviews().length > 0}>
								<h2 class='text-strong border-line border-b px-3 pt-4 pb-1.5 text-[13px] font-medium'>
									{content.waiting.value}
								</h2>
								<ul>
									<For each={reviews()}>
										{review => <ReviewRow review={review} arrived={arrivedReview(review.id)} />}
									</For>
								</ul>
								<h2 class='text-strong border-line border-b px-3 pt-4 pb-1.5 text-[13px] font-medium'>
									{content.runs.value}
								</h2>
							</Show>
							<Show
								when={runs().length > 0}
								fallback={<p class='text-muted px-4 py-4 text-[13px]'>{content.noRuns.value}</p>}
							>
								<ul>
									<For each={runs()}>
										{run => (
											<RunRow
												run={run}
												selected={selected()?.id === run.id}
												highlight={highlightOf(run)}
												onSelect={() => selectRun(run.id)}
											/>
										)}
									</For>
								</ul>
							</Show>
						</section>
						<section class='min-w-0 flex-1 overflow-y-auto px-8 py-6'>
							<Show
								when={selected()}
								fallback={
									<Show
										when={available()}
										fallback={
											<div class='flex flex-col items-start gap-2'>
												<h2 class='text-strong text-[15px] font-semibold'>{content.emptyTitle.value}</h2>
												<p class='text-muted max-w-96 text-[13px] text-pretty'>{content.emptyDetail.value}</p>
											</div>
										}
									>
										<p class='text-muted text-[13px]'>{content.selectHint.value}</p>
									</Show>
								}
							>
								{run => (
									<div class='flex flex-col gap-5'>
										<div class='flex flex-col gap-1'>
											<div class='flex flex-wrap items-center gap-2'>
												<span class={`font-mono text-[12px] ${TONE[run().status]}`}>
													{content.statuses[run().status].value}
												</span>
												<h2 class='text-strong text-[20px]/7 font-semibold'>{run().goal || content.untitled.value}</h2>
											</div>
											<span class='text-muted font-mono text-[11px]'>
												{run().repo} · {content.started({ age: formatAge(run().startedAt, now()) }).value}
											</span>
										</div>
										<section aria-labelledby='checks-measured'>
											<h3 id='checks-measured' class='text-strong pb-1 text-[13px] font-medium'>
												{content.checks.value}
											</h3>
											<Show
												when={(run().checks ?? []).length > 0}
												fallback={<p class='text-muted text-xs'>{content.noRuns.value}</p>}
											>
												<ul class='border-line border-t border-b'>
													<For each={run().checks ?? []}>
														{check => (
															<li class='border-line flex flex-col gap-1 border-b py-2'>
																<div class='flex items-center gap-2'>
																	<span class={`w-24 shrink-0 font-mono text-[11px] ${RESULT_TONE[check.status]}`}>
																		{check.status}
																	</span>
																	<span class='text-fg min-w-0 flex-1 truncate text-[13px]'>{check.name}</span>
																	<span class='text-muted font-mono text-[11px]'>{check.source}</span>
																	<Show when={check.durationMs !== undefined}>
																		<span class='text-faint font-mono text-[11px]'>{String(check.durationMs)}ms</span>
																	</Show>
																</div>
																<Show when={check.command}>
																	{command => <code class='text-muted font-mono text-[11px]'>{command()}</code>}
																</Show>
																<Show when={check.status === 'fail' && check.output}>
																	{output => (
																		<pre class='bg-dim/50 max-h-48 overflow-auto p-2 font-mono text-[11px]/5 whitespace-pre-wrap select-text'>
																			{output()}
																		</pre>
																	)}
																</Show>
															</li>
														)}
													</For>
												</ul>
											</Show>
											<Show when={(run().notConfigured ?? []).length > 0}>
												<p class='text-faint pt-2 font-mono text-[11px]'>
													{content.notConfigured({ names: (run().notConfigured ?? []).join(', ') }).value}
												</p>
											</Show>
											<Show when={(run().skipped ?? []).length > 0}>
												<p class='text-faint font-mono text-[11px]'>
													{content.skipped({ names: (run().skipped ?? []).join(', ') }).value}
												</p>
											</Show>
										</section>
										<section aria-labelledby='checks-judgments'>
											<h3 id='checks-judgments' class='text-strong pb-1 text-[13px] font-medium'>
												{content.judgments.value}
											</h3>
											<Show
												when={(run().judgments ?? []).length > 0}
												fallback={<p class='text-muted text-xs'>{content.noJudgments.value}</p>}
											>
												<ul class='flex list-disc flex-col gap-1 pl-5 text-[13px]'>
													<For each={run().judgments ?? []}>{judgment => <li>{judgment}</li>}</For>
												</ul>
											</Show>
										</section>
									</div>
								)}
							</Show>
						</section>
					</div>
				</Show>
			</Show>
		</div>
	)
}

export { ChecksPage }
