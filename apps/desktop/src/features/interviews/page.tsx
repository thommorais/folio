import {
	durableAnswers,
	interviewRounds,
	type Interview,
	type InterviewQuestion,
	nextQuestion,
	openQuestions,
	settledCount,
} from '@thom/desktop-core/domain/interview'
import { isQuestionTicket } from '@thom/desktop-core/domain/ticket'
import type { FinishedInterview, InterviewFinishInput, InterviewsError } from '@thom/desktop-core/ports/interviews'
import { useParams } from '@solidjs/router'
import { createEffect, createMemo, createSignal, For, Show } from 'solid-js'
import type { Safe } from '@thom/safe-return'
import { useIntlayer } from 'solid-intlayer'
import { fromPromise } from 'xstate'
import { useActor } from '_/app/actor/use-actor'
import { useDataRefresh } from '_/app/refresh'
import { useContainer } from '_/app/container'
import { decisionPath, interviewPath, ticketPath } from '_/app/route-paths'
import { Check, CaretRight as ChevronRight, SkipForward } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { Button } from '_/components/ui/button'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { Gone } from '_/components/states/gone'
import { PageHeader } from '_/features/project/page-header'
import { type InterviewData, interviewMachine } from './interview.machine'

const timeOf = (date: Date) => new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit' }).format(date)

const QuestionNav = (props: {
	readonly interview: Interview
	readonly selected?: string
	readonly onSelect: (question: InterviewQuestion) => void
}) => {
	const content = useIntlayer('interview')
	const statusWord = (question: InterviewQuestion) =>
		question.status === 'answered'
			? content.answered.value
			: question.status === 'skipped'
				? content.skipped.value
				: content.open.value

	return (
		<nav
			class='bg-panel border-line flex w-64 shrink-0 flex-col gap-4 overflow-y-auto border-r p-4'
			aria-label={content.title.value}
		>
			<For each={interviewRounds(props.interview)}>
				{round => (
					<section class='flex flex-col gap-1'>
						<h2 class='text-muted text-[11px]'>{content.round({ round: String(round.round) }).value}</h2>
						<ul>
							<For each={round.questions}>
								{question => (
									<li>
										<button
											type='button'
											aria-current={props.selected === question.id ? 'true' : undefined}
											class='hover:bg-dim aria-[current=true]:bg-dim flex w-full items-start gap-2 px-1.5 py-1.5 text-left'
											onClick={() => props.onSelect(question)}
										>
											<span
												class={`mt-0.5 size-2 shrink-0 rounded-full ${
													question.status === 'answered'
														? 'bg-mint'
														: question.status === 'skipped'
															? 'bg-faint'
															: 'border-line border'
												}`}
											/>
											<span class='flex min-w-0 flex-1 flex-col'>
												<span class='text-fg truncate text-[13px]'>{question.title}</span>
												<span class='text-faint font-mono text-[10px]'>{statusWord(question)}</span>
											</span>
										</button>
									</li>
								)}
							</For>
						</ul>
					</section>
				)}
			</For>
		</nav>
	)
}

const QuestionCard = (props: {
	readonly question: InterviewQuestion
	readonly index: number
	readonly answerable: boolean
	readonly pending?: 'answer' | 'skip'
	readonly onAnswer: (input: { option?: string; text?: string }) => void
	readonly onSkip: () => void
}) => {
	const content = useIntlayer('interview')
	const [option, setOption] = createSignal<string>()
	const [text, setText] = createSignal('')
	const canSend = () => option() !== undefined || text().trim() !== ''

	return (
		<article class='mx-auto flex w-full max-w-200 flex-col gap-4 px-8 py-6'>
			<span class='text-muted font-mono text-[11px]'>
				{content.question({ round: String(props.question.round), number: String(props.index + 1) }).value}
			</span>
			<h1 class='text-strong text-[22px]/7 font-semibold'>{props.question.title}</h1>
			<p class='text-muted text-[13px]/6 select-text'>{props.question.body}</p>
			<Show when={props.question.options.length > 0}>
				<div class='flex flex-col gap-2'>
					<For each={props.question.options}>
						{(item, index) => (
							<button
								type='button'
								aria-pressed={option() === item.key ? 'true' : 'false'}
								disabled={!props.answerable}
								class='border-line aria-pressed:border-fg enabled:hover:bg-dim/40 flex items-start gap-2 border p-2.5 text-left aria-pressed:border-2'
								onClick={() => {
									setOption(item.key)
									setText('')
								}}
							>
								<span class='text-muted font-mono text-[11px] uppercase'>{String.fromCharCode(65 + index())}</span>
								<span class='text-fg min-w-0 flex-1 text-[13px]'>{item.text}</span>
								<Show when={props.question.recommendation?.option === item.key}>
									<span class='text-amber shrink-0 font-mono text-[10px]'>{content.recommended.value}</span>
								</Show>
							</button>
						)}
					</For>
				</div>
			</Show>
			<Show when={props.question.recommendation}>
				{recommendation => (
					<p class='text-muted text-xs text-pretty'>
						{content.why({ option: recommendation().option, why: recommendation().why }).value}
					</p>
				)}
			</Show>
			<Show when={props.question.answer}>
				{answer => (
					<div class='border-line bg-dim/40 border p-3'>
						<h3 class='text-muted pb-1 text-[11px]'>{content.answer.value}</h3>
						<p class='text-fg text-[13px] select-text'>
							{answer().option !== undefined
								? (props.question.options.find(item => item.key === answer().option)?.text ?? answer().option)
								: answer().text}
						</p>
					</div>
				)}
			</Show>
			<Show when={props.answerable}>
				<textarea
					aria-label={content.answer.value}
					placeholder={content.answerPlaceholder.value}
					class='border-field text-fg min-h-24 w-full resize-y border bg-transparent p-2.5 text-[13px]'
					value={text()}
					onInput={event => {
						setText(event.currentTarget.value)
						if (event.currentTarget.value.trim() !== '') setOption(undefined)
					}}
				/>
				<div class='flex items-center gap-2'>
					<button
						type='button'
						class='folio-primary inline-flex h-7.5 items-center gap-1.5 px-2.5 text-[13px] hover:opacity-90 disabled:opacity-40'
						disabled={!canSend() || props.pending !== undefined}
						onClick={() => props.onAnswer(option() === undefined ? { text: text().trim() } : { option: option() })}
					>
						<Icon svg={Check} />
						{props.pending === 'answer' ? content.sending.value : content.send.value}
					</button>
					<button
						type='button'
						class='text-muted hover:text-fg inline-flex h-7.5 items-center gap-1.5 px-2 text-[13px]'
						disabled={props.pending !== undefined}
						onClick={() => props.onSkip()}
					>
						<Icon svg={SkipForward} />
						{props.pending === 'skip' ? content.skipping.value : content.skip.value}
					</button>
				</div>
			</Show>
		</article>
	)
}

const ThreadRail = (props: { readonly question: InterviewQuestion; readonly terms: Interview['terms'] }) => {
	const content = useIntlayer('interview')

	return (
		<aside
			class='border-line flex w-72 shrink-0 flex-col gap-4 overflow-y-auto border-l p-4'
			aria-label={content.thread.value}
		>
			<section class='flex flex-col gap-2'>
				<h2 class='text-muted text-[11px]'>{content.thread.value}</h2>
				<Show
					when={props.question.thread.length > 0}
					fallback={<p class='text-faint text-xs'>{content.noThread.value}</p>}
				>
					<For each={props.question.thread}>
						{message => (
							<div class='flex flex-col gap-0.5'>
								<span class='text-muted font-mono text-[10px]'>
									{message.role} · {timeOf(message.at)}
								</span>
								<p class='text-fg text-xs select-text'>{message.body}</p>
							</div>
						)}
					</For>
				</Show>
			</section>
			<Show when={props.terms.length > 0}>
				<section class='flex flex-col gap-2'>
					<h2 class='text-muted text-[11px]'>{content.terms.value}</h2>
					<For each={props.terms}>
						{term => (
							<div class='flex flex-col gap-0.5'>
								<span class='text-fg font-mono text-[11px]'>{term.term}</span>
								<span class='text-muted text-xs'>{term.definition}</span>
							</div>
						)}
					</For>
				</section>
			</Show>
		</aside>
	)
}

const FinishForm = (props: {
	readonly interview: Interview
	readonly resolves: boolean
	readonly onFinish: (input: InterviewFinishInput) => Promise<InterviewsError | undefined>
	readonly onCancel: () => void
}) => {
	const content = useIntlayer('interview')
	const [answer, setAnswer] = createSignal('')
	const [doc, setDoc] = createSignal('')
	const [pending, setPending] = createSignal(false)
	const [error, setError] = createSignal<InterviewsError>()
	const open = () => openQuestions(props.interview).length

	const submit = async () => {
		const input = { answer: answer().trim(), doc: doc().trim() }
		if (props.resolves && (input.answer === '' || input.doc === '')) {
			setError('invalid')
			return
		}
		setPending(true)
		setError(undefined)
		const failure = await props.onFinish(input)
		setPending(false)
		setError(failure)
	}

	return (
		<section class='border-line flex shrink-0 flex-col gap-3 border-t px-8 py-5' aria-label={content.finishTitle.value}>
			<h2 class='text-strong text-[15px] font-semibold'>{content.finishTitle.value}</h2>
			<p class='text-muted text-xs'>
				{open() > 0
					? content.finishBlocked({ count: String(open()) }).value
					: (props.resolves ? content.finishEffect : content.finishKeeps)({
							count: String(durableAnswers(props.interview)),
						}).value}
			</p>
			<Show when={props.resolves}>
				<label class='text-muted flex flex-col gap-1 text-xs'>
					{content.finalAnswer.value}
					<textarea
						placeholder={content.finalAnswerPlaceholder.value}
						class='border-field text-fg min-h-16 border bg-transparent p-2 text-[13px]'
						value={answer()}
						onInput={event => setAnswer(event.currentTarget.value)}
					/>
				</label>
				<label class='text-muted flex flex-col gap-1 text-xs'>
					{content.finalDoc.value}
					<textarea
						placeholder={content.finalDocPlaceholder.value}
						class='border-field text-fg min-h-32 border bg-transparent p-2 font-mono text-xs'
						value={doc()}
						onInput={event => setDoc(event.currentTarget.value)}
					/>
				</label>
			</Show>
			<Show when={error()}>
				{failure => (
					<p role='alert' class='text-red text-xs'>
						{content.finishErrors[failure()].value}
					</p>
				)}
			</Show>
			<div class='flex gap-1.5'>
				<Button tone='primary' disabled={pending() || open() > 0} onClick={() => void submit()}>
					{pending() ? content.finishing.value : content.finish.value}
				</Button>
				<Button tone='ghost' disabled={pending()} onClick={() => props.onCancel()}>
					{content.cancel.value}
				</Button>
			</div>
		</section>
	)
}

const InterviewRoom = (props: {
	readonly project: string
	readonly interview: Interview
	readonly onReplace: (interview: Interview) => void
}) => {
	const content = useIntlayer('interview')
	const { interviews, tickets } = useContainer()
	const [selectedId, setSelectedId] = createSignal<string>()
	const [pending, setPending] = createSignal<'answer' | 'skip' | 'complete'>()
	const [error, setError] = createSignal<InterviewsError>()
	const [finishing, setFinishing] = createSignal(false)
	const [finished, setFinished] = createSignal<FinishedInterview>()
	const current = () =>
		props.interview.questions.find(question => question.id === selectedId()) ?? nextQuestion(props.interview)
	const currentId = createMemo(() => current()?.id)
	const [resolves, setResolves] = createSignal(true)
	const settled = () =>
		props.interview.status === 'active' &&
		props.interview.questions.length > 0 &&
		openQuestions(props.interview).length === 0
	createEffect(
		() => [props.project, props.interview.ticketId] as const,
		([project, ticket]) => {
			if (ticket === undefined) return
			void tickets.get(project, ticket).then(result => {
				if (result.success) setResolves(isQuestionTicket(result.data))
			})
		},
	)

	const answer = async (question: InterviewQuestion, input: { option?: string; text?: string }) => {
		setSelectedId(question.id)
		setPending('answer')
		setError(undefined)
		const result = await interviews.answer(props.project, props.interview.slug, question.id, input)
		setPending(undefined)
		if (!result.success) {
			setError(result.error)
			return
		}
		props.onReplace(result.data)
	}
	const skip = async (question: InterviewQuestion) => {
		setSelectedId(question.id)
		setPending('skip')
		setError(undefined)
		const result = await interviews.skip(props.project, props.interview.slug, question.id)
		setPending(undefined)
		if (!result.success) {
			setError(result.error)
			return
		}
		props.onReplace(result.data)
	}
	const complete = async () => {
		setPending('complete')
		setError(undefined)
		const result = await interviews.complete(props.project, props.interview.slug)
		setPending(undefined)
		if (!result.success) {
			setError(result.error)
			return
		}
		props.onReplace(result.data)
	}
	const finish = async (input: InterviewFinishInput): Promise<InterviewsError | undefined> => {
		const result = await interviews.finish(props.project, props.interview.slug, input)
		if (!result.success) return result.error
		setFinishing(false)
		setFinished(result.data)
		props.onReplace(result.data.interview)
		return undefined
	}

	return (
		<div class='flex h-full flex-col'>
			<PageHeader
				title={props.interview.topic}
				hint={
					content.settled({
						settled: String(settledCount(props.interview)),
						total: String(props.interview.questions.length),
					}).value
				}
				actions={
					<Show when={props.interview.status === 'active' && !finishing()}>
						<button
							type='button'
							class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7.5 items-center rounded-[5px] border px-2.5 text-[13px]'
							disabled={pending() !== undefined}
							onClick={() => (props.interview.ticketId === undefined ? void complete() : setFinishing(true))}
						>
							{pending() === 'complete' ? content.finishing.value : content.finish.value}
						</button>
					</Show>
				}
			/>
			<div class='border-line flex h-9 shrink-0 items-center gap-1.5 border-b px-4'>
				<a href={interviewPath(props.project)} class='text-muted hover:text-fg text-[13px]'>
					{content.backToInterviews.value}
				</a>
				<Icon svg={ChevronRight} class='text-faint size-3' />
				<span class='text-muted font-mono text-[11px]'>{content.status[props.interview.status].value}</span>
				<span class='flex-1' />
				<span class='text-muted font-mono text-[11px]'>
					{content.count({ count: String(openQuestions(props.interview).length) }).value}
				</span>
			</div>
			<Show when={finished()}>
				{result => (
					<div
						role='status'
						class='border-line text-fg flex shrink-0 items-center gap-3 border-b px-8 py-3 text-[13px]'
					>
						<span>
							{
								(result().resolved ? content.finished : content.finishedOpen)({ count: String(result().decisions) })
									.value
							}
						</span>
						<a class='text-muted hover:text-fg underline' href={ticketPath(props.project, result().ticket)}>
							{content.ticketLink.value}
						</a>
						<Show when={result().decisions > 0}>
							<a class='text-muted hover:text-fg underline' href={decisionPath(props.project)}>
								{content.openDecisions.value}
							</a>
						</Show>
					</div>
				)}
			</Show>
			<Show when={settled() && !finishing()}>
				<div role='status' class='border-line flex shrink-0 flex-col gap-1 border-b px-8 py-3'>
					<span class='text-fg text-[13px]'>{content.settledTitle.value}</span>
					<span class='text-muted text-xs'>{content.settledDetail.value}</span>
				</div>
			</Show>
			<div class='flex min-h-0 flex-1'>
				<QuestionNav
					interview={props.interview}
					selected={currentId()}
					onSelect={question => setSelectedId(question.id)}
				/>
				<div class='min-w-0 flex-1 overflow-y-auto'>
					<Show
						when={currentId()}
						keyed
						fallback={<p class='text-muted m-8 text-[13px]'>{content.noQuestions.value}</p>}
					>
						<Show when={current()}>
							{question => (
								<>
									<Show when={error()}>
										{failure => (
											<p role='alert' class='text-red px-8 pt-4 text-xs'>
												{content.errors[failure()].value}
											</p>
										)}
									</Show>
									<QuestionCard
										question={question()}
										index={props.interview.questions.findIndex(item => item.id === question().id)}
										answerable={props.interview.status === 'active' && question().status === 'open'}
										pending={pending() === 'skip' ? 'skip' : pending() === 'answer' ? 'answer' : undefined}
										onAnswer={input => void answer(question(), input)}
										onSkip={() => void skip(question())}
									/>
								</>
							)}
						</Show>
					</Show>
				</div>
				<Show when={current()}>{question => <ThreadRail question={question()} terms={props.interview.terms} />}</Show>
			</div>
			<Show when={finishing() && props.interview.status === 'active'}>
				<FinishForm
					interview={props.interview}
					resolves={resolves()}
					onFinish={finish}
					onCancel={() => setFinishing(false)}
				/>
			</Show>
		</div>
	)
}

const InterviewPage = () => {
	const content = useIntlayer('interview')
	const params = useParams<{ readonly project: string; readonly interview?: string }>()
	const container = useContainer()
	const [snapshot, send] = useActor(
		interviewMachine.provide({
			actors: {
				load: fromPromise(
					async ({
						input,
					}: {
						input: { project: string; interview?: string }
					}): Promise<Safe<InterviewData, InterviewsError>> => {
						const listed = await container.interviews.list(input.project)
						if (!listed.success) return listed
						if (input.interview === undefined) return { success: true as const, data: { list: listed.data } }
						const current = await container.interviews.get(input.project, input.interview)
						if (!current.success) return current
						return { success: true as const, data: { list: listed.data, current: current.data } }
					},
				),
			},
		}),
	)
	useDataRefresh(() => send({ type: 'RETRY' }))
	createEffect(
		() => [params.project, params.interview] as const,
		([project, interview]) => send({ type: 'LOAD', project, interview }),
	)
	const data = () => snapshot().context.data
	const current = () => data()?.current
	const list = () => data()?.list ?? []
	const loading = () => snapshot().matches('loading') || snapshot().matches('idle')

	return (
		<Show
			when={params.interview}
			fallback={
				<div class='flex h-full flex-col'>
					<PageHeader title={content.title.value} hint={content.hint.value} />
					<div class='h-full overflow-y-auto'>
						<div class='mx-auto flex w-full max-w-220 flex-col px-[max(1.5rem,var(--shell-inset,0px))] pb-16'>
							<Show when={snapshot().matches('failed')}>
								<LoadError class='mt-5' message={content.loadFailed.value} onRetry={() => send({ type: 'RETRY' })} />
							</Show>
							<Show when={!loading()} fallback={<RowSkeleton class='pt-5' rows={4} />}>
								<ul class='pt-4'>
									<For
										each={list()}
										fallback={
											<li class='text-muted py-3 text-[13px]'>
												{content.empty.value} {content.emptyDetail.value}
											</li>
										}
									>
										{interview => (
											<li class='border-line border-b'>
												<a href={interviewPath(params.project, interview.slug)} class='flex h-12 items-center gap-3'>
													<span class='text-fg min-w-0 flex-1 truncate text-[13px]'>{interview.topic}</span>
													<span class='text-muted font-mono text-[11px]'>{content.status[interview.status].value}</span>
													<span class='text-faint font-mono text-[11px]'>
														{content.count({ count: String(openQuestions(interview).length) }).value}
													</span>
												</a>
											</li>
										)}
									</For>
								</ul>
							</Show>
						</div>
					</div>
				</div>
			}
		>
			<Show when={!loading() || current()?.slug === params.interview} fallback={<RowSkeleton class='p-6' rows={6} />}>
				<Show
					when={current()}
					fallback={
						<Gone
							title={content.goneTitle.value}
							detail={content.goneDetail.value}
							backLabel={content.backToInterviews.value}
							backHref={interviewPath(params.project)}
						/>
					}
				>
					{interview => (
						<InterviewRoom
							project={params.project}
							interview={interview()}
							onReplace={next => send({ type: 'REPLACE', interview: next })}
						/>
					)}
				</Show>
			</Show>
		</Show>
	)
}

export { InterviewPage }
