import { Toast } from '@journ/bloom-solid/toast'
import { failedRuns } from '@thom/desktop-core/domain/check'
import { initials } from '@thom/desktop-core/domain/workspace'
import { WorkspaceError } from '@thom/desktop-core/ports/workspace'
import { err, ok, type Safe } from '@thom/safe-return'
import { useLocation, useNavigate } from '@solidjs/router'
import type { JSX } from '@solidjs/web'
import { createEffect, createSignal, Match, onSettled, Show, Switch } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { cn } from 'tailwind-variants'
import { fromPromise } from 'xstate'
import { useActor } from '_/app/actor/use-actor'
import { type Container, useContainer } from '_/app/container'
import { installLinkHandler } from '_/app/links'
import { deepLinkPath, homePath, projectPath, workspacePath } from '_/app/route-paths'
import { createThemeControl } from '_/app/theme'
import { SidebarThin as PanelLeft } from '_/assets/phosphor'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { modalOpen } from '_/components/ui/modal'
import { NoticeProvider, useNotify } from '_/components/ui/notice'
import { IconButton } from '_/components/ui/icon-button'
import { installRefreshListener, useDataRefresh } from '_/app/refresh'
import { useRunToasts } from '_/features/checks/use-run-toasts'
import { useWorkspaceInbox } from '_/features/inbox/use-inbox'
import { CommandPalette } from '_/features/search/palette'
import { ShortcutSheet } from './shortcut-sheet'
import { CreateWorkspace } from './create-workspace'
import { OpenWorkspace } from './open-workspace'
import { ShellContext } from './shell-context'
import { type ShellData, shellMachine } from './shell.machine'
import { Sidebar } from './sidebar'

const LAST_WORKSPACE_KEY = 'folio.workspace'
const SIDEBAR_KEY = 'folio.sidebar'

const loadShellData = async (container: Container): Promise<Safe<ShellData, WorkspaceError>> => {
	const status = await container.workspace.status()
	if (!status.success) return status
	const projects = await container.projects.list()
	if (!projects.success) return err(WorkspaceError.Unavailable)

	return ok({
		workspace: status.data,
		projects: projects.data.filter(project => !project.archived),
	})
}

const insideMacTauri = (): boolean => '__TAURI_INTERNALS__' in window && navigator.userAgent.includes('Mac')

const collapsedInset = (): string => (insideMacTauri() ? '116px' : '44px')

const SwitchError = (props: { readonly error?: WorkspaceError }) => {
	const content = useIntlayer('navigation')
	const notify = useNotify()
	createEffect(
		() => (props.error === undefined ? undefined : content.switchFailed[props.error].value),
		text => {
			if (text !== undefined) notify({ text })
		},
	)
	return null
}

const AppShell = (props: { readonly children?: JSX.Element }) => {
	const content = useIntlayer('navigation')
	const container = useContainer()
	const themeControl = createThemeControl()
	const [collapsed, setCollapsed] = createSignal(window.localStorage.getItem(SIDEBAR_KEY) === 'hidden')
	const showSidebar = (shown: boolean) => {
		setCollapsed(!shown)
		if (shown) window.localStorage.removeItem(SIDEBAR_KEY)
		else window.localStorage.setItem(SIDEBAR_KEY, 'hidden')
	}
	const [overlayOpen, setOverlayOpen] = createSignal(false)
	const [paletteOpen, setPaletteOpen] = createSignal(false)
	const [sheetOpen, setSheetOpen] = createSignal(false)
	const account = container.account?.current()
	const navigate = useNavigate()
	const enter = async (path: string) => {
		const previous = data()?.workspace.root
		const loaded = await loadShellData(container)
		if (!loaded.success) {
			if (previous !== undefined) await container.workspace.open(previous)
			return loaded
		}
		window.localStorage.setItem(LAST_WORKSPACE_KEY, path)
		if (previous !== undefined) {
			navigate(homePath())
			void countChecks()
		}
		return loaded
	}
	const [snapshot, send] = useActor(
		shellMachine.provide({
			actors: {
				load: fromPromise(async () => {
					const loaded = await loadShellData(container)
					const saved = window.localStorage.getItem(LAST_WORKSPACE_KEY)
					if (loaded.success || loaded.error !== WorkspaceError.NotOpen || !saved) return loaded
					const reopened = await container.workspace.open(saved)
					return reopened.success ? loadShellData(container) : loaded
				}),
				open: fromPromise(async ({ input }: { input: string }) => {
					const opened = await container.workspace.open(input)
					if (!opened.success) return opened
					return enter(input)
				}),
				create: fromPromise(async ({ input }: { input: { path: string; name: string } }) => {
					const created = await container.workspace.create(input.path, input.name)
					if (!created.success) return created
					return enter(input.path)
				}),
			},
		}),
	)

	const data = () => snapshot().context.data
	const [checkCounts, setCheckCounts] = createSignal({ failed: 0, waiting: 0 })
	const toastRuns = useRunToasts()
	const countChecks = async () => {
		if (container.checks === undefined) return
		const [runs, reviews] = await Promise.all([container.checks.list(), container.checks.reviews()])
		if (runs.success) toastRuns(runs.data)
		setCheckCounts({
			failed: runs.success ? failedRuns(runs.data) : 0,
			waiting: reviews.success ? reviews.data.length : 0,
		})
	}
	useDataRefresh(() => void countChecks())
	onSettled(() => {
		void countChecks()
		return container.checks?.watch(() => void countChecks())
	})
	const chooseFolder = async () => {
		const path = await container.folders?.pick()
		if (path && path !== data()?.workspace.root) send({ type: 'OPEN', path })
	}
	const location = useLocation()
	createEffect(
		() => location.pathname,
		() => {
			setOverlayOpen(false)
		},
	)

	onSettled(() => installLinkHandler(path => navigate(path, { resolve: false })))

	onSettled(() =>
		container.links.onOpen(url => {
			const path = deepLinkPath(url)
			if (path) navigate(path)
		}),
	)

	onSettled(() => {
		let goPending = false
		let goTimer: ReturnType<typeof setTimeout> | undefined
		const isTyping = (target: EventTarget | null) =>
			target instanceof HTMLElement &&
			(target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName))
		const projectSlug = () => {
			const match = /^\/projects\/([^/]+)/.exec(location.pathname)
			if (match?.[1]) return decodeURIComponent(match[1])
			return snapshot().context.data?.projects[0]?.slug
		}
		const goTo = (key: string) => {
			const project = projectSlug()
			const target =
				key === 'i'
					? workspacePath('inbox')
					: key === 'h'
						? homePath()
						: key === 't' && project !== undefined
							? projectPath(project, 'tickets')
							: key === 'd' && project !== undefined
								? projectPath(project, 'docs')
								: key === 'p' && project !== undefined
									? projectPath(project, 'plans')
									: key === 'a' && project !== undefined
										? projectPath(project, 'activity')
										: undefined
			if (target !== undefined) navigate(target)
		}
		const onKey = (event: KeyboardEvent) => {
			if (modalOpen() && !paletteOpen() && !sheetOpen()) return
			if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
				event.preventDefault()
				setSheetOpen(false)
				setPaletteOpen(open => !open)
				return
			}
			if (event.metaKey || event.ctrlKey || event.altKey || isTyping(event.target)) return
			if (event.key === 'Escape') {
				if (sheetOpen()) {
					event.preventDefault()
					setSheetOpen(false)
				}
				return
			}
			if (paletteOpen()) return
			if (goPending) {
				goPending = false
				clearTimeout(goTimer)
				if (event.key !== 'g') {
					event.preventDefault()
					goTo(event.key)
					return
				}
			}
			if (event.key === 'g') {
				goPending = true
				clearTimeout(goTimer)
				goTimer = setTimeout(() => {
					goPending = false
				}, 1000)
				return
			}
			if (event.key === '?') {
				event.preventDefault()
				setPaletteOpen(false)
				setSheetOpen(open => !open)
			}
		}
		window.addEventListener('keydown', onKey)
		return () => {
			window.removeEventListener('keydown', onKey)
			clearTimeout(goTimer)
		}
	})

	return (
		<>
			<Switch>
				<Match when={snapshot().matches('closed') || snapshot().matches('opening')}>
					<OpenWorkspace
						error={snapshot().context.openError}
						pending={snapshot().matches('opening')}
						initialPath={window.localStorage.getItem(LAST_WORKSPACE_KEY) ?? ''}
						onOpen={path => send({ type: 'OPEN', path })}
						onChoose={container.folders ? chooseFolder : undefined}
					/>
				</Match>
				<Match when={snapshot().matches('missing') || snapshot().matches('creating')}>
					<CreateWorkspace
						path={snapshot().context.path ?? ''}
						error={snapshot().context.createError}
						pending={snapshot().matches('creating')}
						onCreate={name => send({ type: 'CREATE', name })}
						current={data()?.workspace.name}
						onBack={() => send({ type: 'BACK' })}
					/>
				</Match>
				<Match when={snapshot().matches('failed')}>
					<main class='flex h-full flex-col'>
						<div data-tauri-drag-region class='h-9 shrink-0' />
						<LoadError class='m-6' message={content.loadFailed.value} onRetry={() => send({ type: 'RETRY' })} />
					</main>
				</Match>
				<Match when={data()}>
					{loaded => (
						<Show when={loaded().workspace.root} keyed>
							{(_root: string) => {
								const inbox = useWorkspaceInbox()
								onSettled(() => installRefreshListener(() => inbox.refresh()))
								return (
									<ShellContext
										value={{
											inbox,
											projectChanged: project => send({ type: 'PROJECT_CHANGED', project }),
											workspace: () => loaded().workspace,
											projects: () => loaded().projects,
											reload: () => send({ type: 'RETRY' }),
										}}
									>
										<NoticeProvider>
											<SwitchError error={snapshot().context.openError} />
											<div class='@container/shell relative flex h-full'>
												<Show when={!collapsed() || overlayOpen()}>
													<div
														class={cn(
															'flex h-full shrink-0',
															collapsed() && '@min-[800px]/shell:hidden',
															overlayOpen()
																? '@max-[800px]/shell:absolute @max-[800px]/shell:inset-y-0 @max-[800px]/shell:left-0 @max-[800px]/shell:z-30 @max-[800px]/shell:shadow-[8px_0_24px_-12px_rgb(0_0_0/0.25)]'
																: '@max-[800px]/shell:hidden',
														)}
													>
														<Sidebar
															workspaceName={loaded().workspace.name}
															projects={loaded().projects}
															unread={inbox.unread().length}
															failedChecks={checkCounts().failed}
															waitingReviews={checkCounts().waiting}
															accountName={account?.name}
															accountInitials={
																account ? initials(account.name) : initials(loaded().workspace.user ?? 'you')
															}
															theme={themeControl.theme()}
															onCycleTheme={themeControl.cycle}
															onToggle={() => showSidebar(false)}
															onCloseOverlay={() => setOverlayOpen(false)}
															onSwitchWorkspace={container.folders ? () => void chooseFolder() : undefined}
															onSearch={() => setPaletteOpen(true)}
															titlebarInset={insideMacTauri()}
															onCreateProject={async name => {
																const created = await container.projects.create(name)
																if (!created.success) return created.error
																send({ type: 'RETRY' })
																navigate(projectPath(created.data.slug, 'tickets'))
																return undefined
															}}
														/>
													</div>
												</Show>
												<div
													data-tauri-drag-region
													class={cn(
														'absolute top-1.5 left-2 z-10 flex h-9 items-center',
														!collapsed() && '@min-[800px]/shell:hidden',
													)}
												>
													<div class={insideMacTauri() ? 'w-[72px]' : ''} />
													<Show when={collapsed()}>
														<IconButton
															icon={PanelLeft}
															label={content.toggleSidebar.value}
															class='size-6.5 @max-[800px]/shell:hidden'
															onClick={() => showSidebar(true)}
														/>
													</Show>
													<IconButton
														icon={PanelLeft}
														label={content.toggleSidebar.value}
														class='size-6.5 @min-[800px]/shell:hidden'
														onClick={() => setOverlayOpen(true)}
													/>
												</div>
												<main
													class='min-w-0 flex-1 overflow-hidden [--shell-inset:var(--shell-inset-wide)] @max-[800px]/shell:[--shell-inset:var(--shell-inset-collapsed)]'
													style={{
														'--shell-inset-collapsed': collapsedInset(),
														'--shell-inset-wide': collapsed() ? collapsedInset() : '0px',
													}}
												>
													{props.children}
												</main>
											</div>
											<CommandPalette open={paletteOpen()} onOpenChange={setPaletteOpen} />
											<ShortcutSheet open={sheetOpen()} onClose={() => setSheetOpen(false)} />
										</NoticeProvider>
									</ShellContext>
								)
							}}
						</Show>
					)}
				</Match>
				<Match when={snapshot().matches('loading')}>
					<div class='@container/shell flex h-full'>
						<div class='border-line bg-sidebar w-62 shrink-0 border-r pt-12 @max-[800px]/shell:hidden'>
							<RowSkeleton rows={6} />
						</div>
					</div>
				</Match>
			</Switch>
			<Toast.Provider position='bottom-right' closeButton />
		</>
	)
}

export { AppShell }
