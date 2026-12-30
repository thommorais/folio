import type { SearchHit } from '@thom/desktop-core/domain/search'
import { groupHits } from '@thom/desktop-core/domain/search'
import { useLocation, useNavigate } from '@solidjs/router'
import { createEffect, createMemo, createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import {
	decisionPath,
	docPath,
	homePath,
	journalEntryPath,
	knowledgePath,
	planPath,
	projectPath,
	searchPath,
	settingsPath,
	ticketPath,
	workspacePath,
} from '_/app/route-paths'
import { useSearch } from './use-search'
import { MagnifyingGlass as Search } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { Modal } from '_/components/ui/modal'
import { useShell } from '_/components/shell/shell-context'
import { useSyncWorkspace } from '_/features/sync/use-sync-workspace'

type PaletteAction = { readonly label: string } & ({ readonly href: string } | { readonly run: () => void })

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
	const records = useIntlayer('records')
	const navigation = useIntlayer('navigation')
	const shell = useShell()
	const location = useLocation()
	const { search, hits, pending, failed } = useSearch()
	const navigate = useNavigate()
	const syncWorkspace = useSyncWorkspace()
	const [query, setQuery] = createSignal('')
	const [active, setActive] = createSignal(0)

	createEffect(
		() => props.open,
		open => {
			if (open) {
				setQuery('')
				setActive(0)
			}
		},
	)

	createEffect(
		() => (props.open ? query() : ''),
		text => {
			setActive(0)
			search(text)
		},
	)
	const project = () => /^\/projects\/([^/]+)/.exec(location.pathname)?.[1] ?? shell.projects()[0]?.slug
	const actions = createMemo(() => {
		const list: PaletteAction[] = [
			{ label: content.goHome.value, href: homePath() },
			{ label: navigation.workspace.inbox.value, href: workspacePath('inbox') },
			{ label: navigation.workspace['my-work'].value, href: workspacePath('my-work') },
			{ label: navigation.workspace.recent.value, href: workspacePath('recent') },
			{ label: navigation.workspace.knowledge.value, href: knowledgePath() },
			{ label: navigation.workspace.checks.value, href: workspacePath('checks') },
			{ label: content.syncWorkspace.value, run: () => void syncWorkspace() },
		]
		const slug = project()
		if (slug !== undefined) {
			list.push(
				{ label: navigation.sections.tickets.value, href: projectPath(slug, 'tickets') },
				{ label: navigation.sections.plans.value, href: projectPath(slug, 'plans') },
				{ label: navigation.sections.docs.value, href: projectPath(slug, 'docs') },
				{ label: navigation.sections.activity.value, href: projectPath(slug, 'activity') },
				{ label: navigation.sections.journal.value, href: projectPath(slug, 'journal') },
				{ label: navigation.sections.decisions.value, href: projectPath(slug, 'decisions') },
				{ label: navigation.sections.interviews.value, href: projectPath(slug, 'interviews') },
				{ label: navigation.projectSettings.value, href: settingsPath(slug) },
			)
		}
		const needle = query().trim().toLowerCase()
		return needle === '' ? list : list.filter(action => action.label.toLowerCase().includes(needle))
	})
	const flat = createMemo(() => hits().filter(hit => hrefOf(hit) !== undefined))
	const activeHit = createMemo(() => flat()[active()])

	const open = (hit: SearchHit | undefined) => {
		const href = hit === undefined ? undefined : hrefOf(hit)
		if (href === undefined) return
		props.onOpenChange(false)
		navigate(href)
	}
	const onKeyDown = (event: KeyboardEvent) => {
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
			<Modal
				label={content.placeholder.value}
				onClose={() => props.onOpenChange(false)}
				class='mx-auto mt-30 w-154 max-w-[90vw] border'
			>
				<div class='border-line flex h-12 shrink-0 items-center gap-2 border-b px-3'>
					<Icon svg={Search} class='text-muted size-4' />
					<input
						autofocus
						type='text'
						aria-label={content.placeholder.value}
						placeholder={content.placeholder.value}
						value={query()}
						spellcheck={false}
						autocomplete='off'
						class='text-fg placeholder:text-faint focus-bare h-full min-w-0 flex-1 bg-transparent text-[15px]'
						onInput={event => setQuery(event.currentTarget.value)}
						onKeyDown={onKeyDown}
					/>
					<kbd class='border-line text-faint border px-1 font-mono text-[10px]'>esc</kbd>
				</div>
				<div class='max-h-96 min-h-24 overflow-y-auto p-2'>
					<Show when={actions().length > 0}>
						<section>
							<h2 class='text-muted px-2 pt-2 pb-1 font-mono text-[11px]'>{content.actions.value}</h2>
							<ul>
								<For each={actions()}>
									{action => (
										<li>
											<a
												href={'href' in action ? action.href : '#'}
												role={'run' in action ? 'button' : undefined}
												class='hover:bg-dim/50 flex items-center gap-3 px-2 py-2'
												onClick={event => {
													event.preventDefault()
													props.onOpenChange(false)
													if ('href' in action) navigate(action.href)
													else action.run()
												}}
											>
												<span class='text-muted w-24 shrink-0 font-mono text-[11px]'>{content.actions.value}</span>
												<span class='text-fg min-w-0 flex-1 truncate text-[13px]'>{action.label}</span>
												<span class='text-faint shrink-0 font-mono text-[10px]'>↵</span>
											</a>
										</li>
									)}
								</For>
							</ul>
						</section>
					</Show>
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
																		<span class='flex min-w-0 items-baseline gap-2'>
																			<span class='text-fg truncate text-[13px]'>{hit.title}</span>
																			<Show when={hit.archived}>
																				<span class='text-faint shrink-0 font-mono text-[10px]'>
																					{records.archivedTag.value}
																				</span>
																			</Show>
																		</span>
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
			</Modal>
		</Show>
	)
}

export { CommandPalette, hrefOf }
