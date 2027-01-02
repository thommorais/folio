import type { Project } from '@thom/desktop-core/domain/project'
import type { ProjectsError } from '@thom/desktop-core/ports/projects'
import { useLocation } from '@solidjs/router'
import { createMemo, createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { type ProjectSection, projectPath, settingsPath, workspacePath } from '_/app/route-paths'
import type { Theme } from '_/app/theme'
import {
	PulseThin as Activity,
	ArrowLeftThin as ArrowLeft,
	ArrowRightThin as ArrowRight,
	BookOpenThin as BookOpen,
	CaretDownThin as ChevronDown,
	CaretRightThin as ChevronRight,
	CaretUpDownThin as ChevronsUpDown,
	UserCircleThin as CircleUser,
	FileTextThin as FileText,
	TrayThin as Inbox,
	SquaresFourThin as LayoutDashboard,
	ListBulletsThin as ListTree,
	ChatTextThin as MessageSquare,
	ChatsThin as MessagesSquare,
	MoonThin as Moon,
	NotebookThin as Notebook,
	SidebarThin as PanelLeft,
	PlusThin as Plus,
	ClockCounterClockwiseThin as RotateCcwClock,
	ScalesThin as Scale,
	MagnifyingGlassThin as Search,
	GearThin as Settings,
	ShieldCheckThin as ShieldCheck,
	SunThin as Sun,
	MoonStarsThin as SunMoon,
	TargetThin as Target,
	Terminal,
} from '_/assets/phosphor'
import logo from '_/assets/logo.svg?raw'
import { Icon } from '_/components/icon'
import { Avatar } from '_/components/ui/avatar'
import { IconButton } from '_/components/ui/icon-button'
import { createPanelWidth, ResizeHandle } from '_/components/ui/resizer'
import { version } from '../../../src-tauri/tauri.conf.json'
import { NavItem } from './nav-item'

const SIDEBAR_PANEL = { key: 'sidebar', min: 200, max: 380 } as const

const SECTIONS: readonly { readonly key: ProjectSection; readonly icon: string }[] = [
	{ key: 'overview', icon: LayoutDashboard },
	{ key: 'tickets', icon: ListTree },
	{ key: 'plans', icon: Target },
	{ key: 'docs', icon: FileText },
	{ key: 'activity', icon: Activity },
	{ key: 'journal', icon: Notebook },
	{ key: 'decisions', icon: Scale },
	{ key: 'interviews', icon: MessagesSquare },
	{ key: 'feedback', icon: MessageSquare },
	{ key: 'sessions', icon: Terminal },
]

const THEME_ICONS: Record<Theme, string> = { system: SunMoon, light: Sun, dark: Moon }

type SidebarProps = {
	readonly workspaceName: string
	readonly projects: readonly Project[]
	readonly unread: number
	readonly failedChecks: number
	readonly waitingReviews: number
	readonly accountName?: string
	readonly accountInitials?: string
	readonly theme: Theme
	readonly onCycleTheme: () => void
	readonly onToggle: () => void
	readonly onCloseOverlay: () => void
	readonly onSearch: () => void
	readonly onSwitchWorkspace?: () => void
	readonly titlebarInset: boolean
	readonly onCreateProject: (name: string) => Promise<ProjectsError | undefined>
}

const NewProjectField = (props: {
	readonly onCreate: (name: string) => Promise<ProjectsError | undefined>
	readonly onClose: () => void
}) => {
	const content = useIntlayer('navigation')
	const [pending, setPending] = createSignal(false)
	const [error, setError] = createSignal<ProjectsError>()

	const submit = async (input: HTMLInputElement) => {
		const name = input.value.trim()
		if (name === '') return props.onClose()
		setPending(true)
		setError(undefined)
		const failure = await props.onCreate(name)
		setPending(false)
		if (failure) {
			setError(failure)
			input.focus()
			return
		}
		props.onClose()
	}

	return (
		<li class='flex flex-col gap-1 px-1 py-0.5'>
			<input
				ref={element => queueMicrotask(() => element.focus())}
				aria-label={content.newProject.name.value}
				placeholder={content.newProject.placeholder.value}
				disabled={pending()}
				spellcheck={false}
				autocomplete='off'
				class='border-field text-fg placeholder:text-faint h-7 border bg-transparent px-2 text-[13px]'
				onKeyDown={(event: KeyboardEvent & { readonly currentTarget: HTMLInputElement }) => {
					if (event.key === 'Enter') {
						event.preventDefault()
						void submit(event.currentTarget)
					}
					if (event.key === 'Escape') {
						event.preventDefault()
						props.onClose()
					}
				}}
				onBlur={(event: FocusEvent & { readonly currentTarget: HTMLInputElement }) => {
					if (!pending() && event.currentTarget.value.trim() === '') props.onClose()
				}}
			/>
			<Show when={error()}>
				{failure => (
					<p role='alert' class='text-red px-0.5 text-[11px]'>
						{content.newProject.errors[failure()].value}
					</p>
				)}
			</Show>
		</li>
	)
}

const currentProject = (pathname: string): string | undefined => {
	const match = /^\/projects\/([^/]+)/.exec(pathname)
	return match?.[1] ? decodeURIComponent(match[1]) : undefined
}

type ProjectBranchProps = {
	readonly project: Project
	readonly open: boolean
	readonly current: boolean
	readonly onToggle: () => void
}

const ProjectBranch = (props: ProjectBranchProps) => {
	const content = useIntlayer('navigation')

	return (
		<li>
			<div class='group relative'>
				<button
					type='button'
					aria-expanded={props.open ? 'true' : 'false'}
					data-current={props.current && !props.open ? '' : undefined}
					aria-label={`${props.open ? content.collapseProject.value : content.expandProject.value}: ${props.project.name}`}
					class='text-fg group-hover:bg-dim data-current:bg-dim flex h-7.5 w-full items-center gap-2 rounded-[5px] px-2 text-left text-[13px]/4 group-hover:pr-8 group-has-focus-visible:pr-8'
					onClick={() => props.onToggle()}
				>
					<Icon svg={props.open ? ChevronDown : ChevronRight} class='text-icon size-4' />
					<span class={`truncate ${props.open ? 'font-medium' : ''}`}>{props.project.name}</span>
				</button>
				<a
					href={settingsPath(props.project.slug)}
					aria-label={`${content.projectSettings.value}: ${props.project.name}`}
					class='text-muted hover:text-fg absolute top-[3px] right-[3px] flex size-6 items-center justify-center opacity-0 group-hover:opacity-100 group-has-focus-visible:opacity-100'
				>
					<Icon svg={Settings} class='size-3.5' />
				</a>
			</div>
			<Show when={props.open}>
				<ul class='border-line my-0.5 ml-4 flex flex-col gap-px border-l pl-[7px]'>
					<For each={SECTIONS}>
						{section => (
							<li>
								<NavItem
									href={projectPath(props.project.slug, section.key)}
									icon={section.icon}
									label={content.sections[section.key].value}
									exact={section.key === 'overview'}
								/>
							</li>
						)}
					</For>
				</ul>
			</Show>
		</li>
	)
}

const Sidebar = (props: SidebarProps) => {
	const content = useIntlayer('navigation')
	const checksMeta = () => {
		const parts = [
			...(props.failedChecks > 0 ? [`${props.failedChecks} ${content.failed.value}`] : []),
			...(props.waitingReviews > 0 ? [`${props.waitingReviews} ${content.waiting.value}`] : []),
		]
		return parts.length > 0 ? parts.join(' · ') : undefined
	}
	const location = useLocation()
	const current = createMemo(() => currentProject(location.pathname))
	const [open, setOpen] = createSignal<ReadonlySet<string>>(() => {
		const slug = current()
		return new Set(slug === undefined ? [] : [slug])
	})
	const panel = createPanelWidth(SIDEBAR_PANEL)
	const [adding, setAdding] = createSignal(false)
	const toggleProject = (slug: string) =>
		setOpen(opened => {
			const next = new Set(opened)
			if (next.has(slug)) next.delete(slug)
			else next.add(slug)
			return next
		})

	return (
		<aside
			class='border-line bg-sidebar relative flex h-full w-62 shrink-0 flex-col gap-0.5 border-r px-2 pt-1.5 pb-2'
			style={panel.style()}
		>
			<div data-tauri-drag-region class='flex h-9 shrink-0 items-center gap-0.5 pr-0.5 pl-1.5'>
				<div data-tauri-drag-region class={`h-full flex-1 ${props.titlebarInset ? 'min-w-[68px]' : ''}`} />
				<IconButton
					icon={PanelLeft}
					label={content.toggleSidebar.value}
					class='size-6.5 @max-[800px]/shell:hidden'
					onClick={() => props.onToggle()}
				/>
				<IconButton
					icon={PanelLeft}
					label={content.toggleSidebar.value}
					class='size-6.5 @min-[800px]/shell:hidden'
					onClick={() => props.onCloseOverlay()}
				/>
				<IconButton icon={ArrowLeft} label={content.back.value} class='size-6.5' onClick={() => history.back()} />
				<IconButton
					icon={ArrowRight}
					label={content.forward.value}
					class='size-6.5'
					onClick={() => history.forward()}
				/>
			</div>
			<button
				type='button'
				class='enabled:hover:bg-dim flex h-8 shrink-0 items-center gap-2 px-2 text-left'
				disabled={props.onSwitchWorkspace === undefined}
				onClick={() => props.onSwitchWorkspace?.()}
				aria-label={`${content.switchWorkspace.value}: ${props.workspaceName}`}
			>
				<Icon svg={logo} class='text-strong size-5' />
				<span class='text-fg flex-1 truncate text-[13px] font-medium'>{props.workspaceName}</span>
				<Show when={props.onSwitchWorkspace}>
					<Icon svg={ChevronsUpDown} class='text-icon size-3.5' />
				</Show>
			</button>
			<button
				type='button'
				class='border-field bg-panel text-muted hover:text-fg mt-1 flex h-8 shrink-0 items-center justify-between gap-2 border px-[7px] text-[13px]/4'
				aria-keyshortcuts='Meta+K'
				onClick={() => props.onSearch()}
			>
				<span class='flex items-center gap-2'>
					<Icon svg={Search} class='text-icon size-4' />
					{content.search.value}
				</span>
				<span class='font-mono text-[11px]'>⌘K</span>
			</button>
			<nav aria-label={content.main.value} class='flex min-h-0 flex-1 flex-col gap-0.5 overflow-y-auto pt-2'>
				<NavItem
					href={workspacePath('inbox')}
					icon={Inbox}
					label={content.workspace.inbox.value}
					meta={props.unread > 0 ? String(props.unread) : undefined}
					metaLabel={`${props.unread} ${content.unread.value}`}
				/>
				<NavItem href={workspacePath('my-work')} icon={CircleUser} label={content.workspace['my-work'].value} />
				<NavItem href={workspacePath('recent')} icon={RotateCcwClock} label={content.workspace.recent.value} />
				<div class='mt-4 flex h-7 shrink-0 items-center justify-between px-2'>
					<h2 class='text-muted text-[11px] font-normal'>{content.projects.value}</h2>
					<IconButton
						icon={Plus}
						label={content.addProject.value}
						class='-mr-1.5 size-6 [&_span]:size-[13px]'
						onClick={() => setAdding(true)}
					/>
				</div>
				<ul class='flex flex-col gap-0.5'>
					<For each={props.projects}>
						{project => (
							<ProjectBranch
								project={project}
								open={open().has(project.slug)}
								current={current() === project.slug}
								onToggle={() => toggleProject(project.slug)}
							/>
						)}
					</For>
					<Show when={adding()}>
						<NewProjectField onCreate={props.onCreateProject} onClose={() => setAdding(false)} />
					</Show>
				</ul>
				<div class='mt-4 flex flex-col gap-0.5'>
					<NavItem href={workspacePath('knowledge')} icon={BookOpen} label={content.workspace.knowledge.value} />
					<NavItem
						href={workspacePath('checks')}
						icon={ShieldCheck}
						label={content.workspace.checks.value}
						meta={checksMeta()}
					/>
				</div>
			</nav>
			<div class='border-line -mx-2 flex h-10 shrink-0 items-center justify-between border-t px-4 pt-2'>
				<span class='flex items-center gap-2'>
					<Show when={props.accountName}>
						{name => (
							<>
								<Avatar initials={props.accountInitials ?? ''} />
								<span class='text-fg text-[13px]'>{name()}</span>
							</>
						)}
					</Show>
					<span aria-label={`${content.version.value} ${version}`} role='note' class='text-muted font-mono text-[11px]'>
						v{version}
					</span>
				</span>
				<IconButton
					icon={THEME_ICONS[props.theme]}
					label={content.theme[props.theme].value}
					class='-mr-1 size-6'
					onClick={() => props.onCycleTheme()}
				/>
			</div>
			<ResizeHandle edge='right' label={content.resizeSidebar.value} panel={panel} />
		</aside>
	)
}

export { currentProject, Sidebar }
