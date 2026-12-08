import { failedRuns } from '@thom/desktop-core/domain/check'
import { initials } from '@thom/desktop-core/domain/workspace'
import { WorkspaceError } from '@thom/desktop-core/ports/workspace'
import { err, ok, type Safe } from '@thom/safe-return'
import { useNavigate } from '@solidjs/router'
import type { JSX } from '@solidjs/web'
import { PanelLeft } from 'lucide-static'
import { createSignal, Match, onSettled, Show, Switch } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { fromPromise } from 'xstate'
import { useActor } from '_/app/actor/use-actor'
import { type Container, useContainer } from '_/app/container'
import { deepLinkPath, projectPath } from '_/app/route-paths'
import { createThemeControl } from '_/app/theme'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { IconButton } from '_/components/ui/icon-button'
import { CommandPalette } from '_/features/search/palette'
import { CreateWorkspace } from './create-workspace'
import { OpenWorkspace } from './open-workspace'
import { ShellContext } from './shell-context'
import { type ShellData, shellMachine } from './shell.machine'
import { Sidebar } from './sidebar'

const LAST_WORKSPACE_KEY = 'folio.workspace'

const loadShellData = async (container: Container): Promise<Safe<ShellData, WorkspaceError>> => {
	const status = await container.workspace.status()
	if (!status.success) return status
	const [projects, inbox, checks] = await Promise.all([
		container.projects.list(),
		container.inbox?.list(),
		container.checks?.list(),
	])
	if (!projects.success) return err(WorkspaceError.Unavailable)

	return ok({
		workspace: status.data,
		projects: projects.data.filter(project => !project.archived),
		unread: inbox?.success ? inbox.data.filter(item => item.unread).length : 0,
		failedChecks: checks?.success ? failedRuns(checks.data) : 0,
	})
}

const insideMacTauri = (): boolean => '__TAURI_INTERNALS__' in window && navigator.userAgent.includes('Mac')

const collapsedInset = (): string => (insideMacTauri() ? '116px' : '44px')

const AppShell = (props: { readonly children?: JSX.Element }) => {
	const content = useIntlayer('navigation')
	const container = useContainer()
	const themeControl = createThemeControl()
	const [collapsed, setCollapsed] = createSignal(false)
	const [paletteOpen, setPaletteOpen] = createSignal(false)
	const account = container.account?.current()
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
					window.localStorage.setItem(LAST_WORKSPACE_KEY, input)
					return loadShellData(container)
				}),
				create: fromPromise(async ({ input }: { input: { path: string; name: string } }) => {
					const created = await container.workspace.create(input.path, input.name)
					if (!created.success) return created
					window.localStorage.setItem(LAST_WORKSPACE_KEY, input.path)
					return loadShellData(container)
				}),
			},
		}),
	)

	const data = () => snapshot().context.data
	const chooseFolder = async () => {
		const path = await container.folders?.pick()
		if (path) send({ type: 'OPEN', path })
	}
	const navigate = useNavigate()

	onSettled(() =>
		container.links.onOpen(url => {
			const path = deepLinkPath(url)
			if (path) navigate(path)
		}),
	)

	onSettled(() => {
		const onKey = (event: KeyboardEvent) => {
			if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
				event.preventDefault()
				setPaletteOpen(open => !open)
			}
		}
		window.addEventListener('keydown', onKey)
		return () => window.removeEventListener('keydown', onKey)
	})

	return (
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
					<ShellContext
						value={{
							workspace: () => loaded().workspace,
							projects: () => loaded().projects,
							reload: () => send({ type: 'RETRY' }),
						}}
					>
						<div class='flex h-full'>
							<Show
								when={!collapsed()}
								fallback={
									<div data-tauri-drag-region class='absolute top-1.5 left-2 z-10 flex h-9 items-center'>
										<div class={insideMacTauri() ? 'w-[72px]' : ''} />
										<IconButton
											icon={PanelLeft}
											label={content.toggleSidebar.value}
											class='size-6.5'
											onClick={() => setCollapsed(false)}
										/>
									</div>
								}
							>
								<Sidebar
									workspaceName={loaded().workspace.name}
									projects={loaded().projects}
									unread={loaded().unread}
									failedChecks={loaded().failedChecks}
									accountName={account?.name}
									accountInitials={account ? initials(account.name) : undefined}
									theme={themeControl.theme()}
									onCycleTheme={themeControl.cycle}
									onToggle={() => setCollapsed(true)}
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
							</Show>
							<main
								class='min-w-0 flex-1 overflow-hidden'
								style={{ '--shell-inset': collapsed() ? collapsedInset() : '0px' }}
							>
								{props.children}
							</main>
						</div>
						<CommandPalette open={paletteOpen()} onOpenChange={setPaletteOpen} />
					</ShellContext>
				)}
			</Match>
			<Match when={snapshot().matches('loading')}>
				<div class='flex h-full'>
					<div class='border-line w-62 shrink-0 border-r pt-12'>
						<RowSkeleton rows={6} />
					</div>
				</div>
			</Match>
		</Switch>
	)
}

export { AppShell }
