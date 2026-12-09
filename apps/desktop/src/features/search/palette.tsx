import type { SearchHit } from '@thom/desktop-core/domain/search'
import { groupHits } from '@thom/desktop-core/domain/search'
import { useNavigate } from '@solidjs/router'
import { Search } from 'lucide-static'
import { createEffect, createSignal, For, onCleanup, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import {
	decisionPath,
	docPath,
	journalEntryPath,
	knowledgePath,
	planPath,
	projectPath,
	searchPath,
	ticketPath,
} from '_/app/route-paths'
import { useContainer } from '_/app/container'
import { Icon } from '_/components/icon'

const hrefOf = (hit: SearchHit): string | undefined => {
	const project = hit.projectSlug
	if (project === undefined) return hit.kind === 'knowledge' ? knowledgePath(hit.slug) : undefined
	if (hit.kind === 'ticket') return hit.slug ? ticketPath(project, hit.slug) : undefined
	if (hit.kind === 'plan') return hit.slug ? planPath(project, hit.slug) : undefined
	if (hit.kind === 'decision') return hit.slug ? decisionPath(project, hit.slug) : undefined
	if (hit.kind === 'doc') return hit.slug ? docPath(project, hit.slug) : undefined
	if (hit.kind === 'journal') return hit.slug ? journalEntryPath(project, hit.slug) : undefined
	if (hit.kind === 'feedback') return projectPath(project, 'feedback')
	return undefined
}

const CommandPalette = (props: { readonly open: boolean; readonly onOpenChange: (open: boolean) => void }) => {
	const content = useIntlayer('search')
	const container = useContainer()
	const navigate = useNavigate()
	const [query, setQuery] = createSignal('')
	const [hits, setHits] = createSignal<readonly SearchHit[]>([])
	const [active, setActive] = createSignal(0)
	const [pending, setPending] = createSignal(false)
	const [failed, setFailed] = createSignal(false)
	let timer: ReturnType<typeof setTimeout> | undefined
	let input: HTMLInputElement | undefined

	createEffect(
		() => props.open,
		open => {
			if (open) {
				setQuery('')
				setHits([])
				setActive(0)
				setFailed(false)
				queueMicrotask(() => input?.focus())
			}
		},
	)

	createEffect(
		() => query(),
		(text, _previous) => {
			clearTimeout(timer)
			setFailed(false)
			const needle = text.trim()
			if (needle === '') {
				setHits([])
				setPending(false)
				setActive(0)
				return
			}
			setPending(true)
			timer = setTimeout(async () => {
				const result = await container.search.query(needle, {})
				if (query().trim() !== needle) return
				setPending(false)
				if (!result.success) {
					setFailed(true)
					setHits([])
					return
				}
				setHits(result.data)
				setActive(0)
			}, 120)
			return () => clearTimeout(timer)
		},
	)

	onCleanup(() => clearTimeout(timer))

	const flat = () => hits().filter(hit => hrefOf(hit) !== undefined)
	const activeHit = () => flat()[active()]
	const open = (hit: SearchHit | undefined) => {
		const href = hit === undefined ? undefined : hrefOf(hit)
		if (href === undefined) return
		props.onOpenChange(false)
		navigate(href)
	}
	const onKeyDown = (event: KeyboardEvent) => {
		if (event.key === 'Escape') {
			event.preventDefault()
			props.onOpenChange(false)
			return
		}
		if (event.key === 'ArrowDown') {
			event.preventDefault()
			setActive(index => Math.min(index + 1, Math.max(flat().length - 1, 0)))
			return
		}
		if (event.key === 'ArrowUp') {
			event.preventDefault()
			setActive(index => Math.max(index - 1, 0))
			return
		}
		if (event.key === 'Enter') {
			event.preventDefault()
			open(activeHit())
		}
	}

	return (
		<Show when={props.open}>
			<div class='bg-scrim fixed inset-0 z-50' onClick={() => props.onOpenChange(false)}>
				<div
					role='dialog'
					aria-modal='true'
					aria-label={content.placeholder.value}
					class='border-line bg-canvas mx-auto mt-30 flex w-154 max-w-[90vw] flex-col border shadow-2xl'
					onClick={event => event.stopPropagation()}
				>
					<div class='border-line flex h-12 shrink-0 items-center gap-2 border-b px-3'>
						<Icon svg={Search} class='text-muted size-4' />
						<input
							ref={element => {
								input = element
							}}
							type='text'
							aria-label={content.placeholder.value}
							placeholder={content.placeholder.value}
							value={query()}
							spellcheck={false}
							autocomplete='off'
							class='text-fg placeholder:text-faint h-full min-w-0 flex-1 bg-transparent text-[15px] outline-none'
							onInput={event => setQuery(event.currentTarget.value)}
							onKeyDown={onKeyDown}
						/>
						<kbd class='border-line text-faint border px-1 font-mono text-[10px]'>esc</kbd>
					</div>
					<div class='max-h-96 min-h-24 overflow-y-auto p-2'>
						<Show
							when={query().trim() !== ''}
							fallback={
								<div class='px-2 py-6'>
									<p class='text-fg text-[13px] font-medium'>{content.emptyTitle.value}</p>
									<p class='text-muted pt-1 text-xs'>{content.emptyDetail.value}</p>
								</div>
							}
						>
							<Show
								when={!pending()}
								fallback={<p class='text-muted px-2 py-3 text-[13px]'>{content.searching.value}</p>}
							>
								<Show
									when={!failed()}
									fallback={<p class='text-red px-2 py-3 text-[13px]'>{content.loadFailed.value}</p>}
								>
									<Show
										when={hits().length > 0}
										fallback={<p class='text-muted px-2 py-3 text-[13px]'>{content.noResults.value}</p>}
									>
										<For each={groupHits(hits())}>
											{group => (
												<section>
													<h2 class='text-muted px-2 pt-2 pb-1 font-mono text-[11px]'>
														{content.kinds[group.kind].value}
													</h2>
													<ul>
														<For each={group.hits}>
															{hit => (
																<li>
																	<a
																		href={hrefOf(hit)}
																		aria-disabled={hrefOf(hit) === undefined ? 'true' : undefined}
																		class={`flex items-center gap-3 px-2 py-2 ${activeHit()?.id === hit.id ? 'bg-dim' : 'hover:bg-dim/50'}`}
																		onMouseEnter={() => setActive(flat().findIndex(item => item.id === hit.id))}
																		onClick={() => open(hit)}
																	>
																		<span class='text-muted w-24 shrink-0 font-mono text-[11px]'>
																			{content.kinds[hit.kind].value}
																		</span>
																		<span class='flex min-w-0 flex-1 flex-col'>
																			<span class='text-fg truncate text-[13px]'>{hit.title}</span>
																			<Show when={hit.snippet}>
																				<span class='text-muted truncate text-xs'>{hit.snippet}</span>
																			</Show>
																		</span>
																		<Show when={hrefOf(hit)}>
																			<span class='text-faint shrink-0 font-mono text-[10px]'>↵</span>
																		</Show>
																	</a>
																</li>
															)}
														</For>
													</ul>
												</section>
											)}
										</For>
									</Show>
								</Show>
							</Show>
						</Show>
					</div>
					<footer class='border-line text-faint flex h-8 shrink-0 items-center gap-3 border-t px-3 font-mono text-[11px]'>
						<span>↑↓ {content.move.value}</span>
						<span>↵ {content.navigate.value}</span>
						<span>esc {content.close.value}</span>
						<Show when={query().trim() !== ''}>
							<a
								href={searchPath(query())}
								class='text-fg ms-auto hover:underline'
								onClick={event => {
									event.preventDefault()
									props.onOpenChange(false)
									navigate(searchPath(query()))
								}}
							>
								{content.viewAll.value}
							</a>
						</Show>
					</footer>
				</div>
			</div>
		</Show>
	)
}

export { CommandPalette, hrefOf }
