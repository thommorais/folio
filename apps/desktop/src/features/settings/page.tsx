import type { SyncStatus } from '@thom/desktop-core/domain/sync'
import type { ProjectsError } from '@thom/desktop-core/ports/projects'
import { useNavigate, useParams } from '@solidjs/router'
import type { JSX } from '@solidjs/web'
import { createEffect, createSignal, onSettled, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { homePath } from '_/app/route-paths'
import { useContainer } from '_/app/container'
import { useShell } from '_/components/shell/shell-context'
import { Gone } from '_/components/states/gone'
import { PageHeader, PageScroll } from '_/features/project/page-header'

const Field = (props: { readonly label: string; readonly for: string; readonly children: JSX.Element }) => (
	<div class='grid grid-cols-[9rem_minmax(0,1fr)] items-start gap-4 py-2'>
		<label for={props.for} class='text-muted pt-1.5 text-[13px]'>
			{props.label}
		</label>
		{props.children}
	</div>
)

const SettingsPage = () => {
	const content = useIntlayer('settings')
	const params = useParams<{ readonly project: string }>()
	const shell = useShell()
	const container = useContainer()
	const navigate = useNavigate()
	const project = () => shell.projects().find(item => item.slug === params.project)
	const [name, setName] = createSignal('')
	const [description, setDescription] = createSignal('')
	const [pending, setPending] = createSignal(false)
	const [saved, setSaved] = createSignal(false)
	const [error, setError] = createSignal<ProjectsError>()
	const [confirming, setConfirming] = createSignal(false)
	const [archiving, setArchiving] = createSignal(false)
	const [syncStatus, setSyncStatus] = createSignal<SyncStatus>()
	const [syncPending, setSyncPending] = createSignal<'init' | 'pull' | 'push' | 'commit'>()
	const [syncError, setSyncError] = createSignal(false)
	const [syncMessage, setSyncMessage] = createSignal('')
	const [commitMessage, setCommitMessage] = createSignal('')

	const loadSync = async () => {
		const result = await container.sync.status()
		if (result.success) setSyncStatus(result.data)
	}
	onSettled(() => {
		void loadSync()
	})
	const runSync = async (action: 'init' | 'pull' | 'push' | 'commit') => {
		setSyncPending(action)
		setSyncError(false)
		setSyncMessage('')
		const result =
			action === 'commit'
				? await container.sync.commit(commitMessage().trim() || 'folio: sync workspace')
				: action === 'init'
					? await container.sync.init()
					: action === 'pull'
						? await container.sync.pull()
						: await container.sync.push()
		setSyncPending(undefined)
		if (!result.success) {
			setSyncError(true)
			return
		}
		setSyncMessage(result.data.message)
		if (action === 'commit') setCommitMessage('')
		void loadSync()
	}

	createEffect(
		() => project(),
		current => {
			if (current === undefined) return
			setName(current.name)
			setDescription(current.description)
		},
	)

	const save = async () => {
		const current = project()
		if (current === undefined) return
		const nextName = name().trim()
		if (nextName === '') {
			setError('invalid')
			return
		}
		setPending(true)
		setSaved(false)
		setError(undefined)
		if (nextName !== current.name) {
			const renamed = await container.projects.rename(current.slug, nextName)
			if (!renamed.success) {
				setPending(false)
				setError(renamed.error)
				return
			}
		}
		if (description().trim() !== current.description) {
			const described = await container.projects.describe(current.slug, description().trim())
			if (!described.success) {
				setPending(false)
				setError(described.error)
				return
			}
		}
		setPending(false)
		setSaved(true)
		shell.reload()
	}

	const archive = async () => {
		const current = project()
		if (current === undefined) return
		if (!confirming()) {
			setConfirming(true)
			return
		}
		setArchiving(true)
		const archived = await container.projects.setArchived(current.slug, true)
		setArchiving(false)
		if (!archived.success) {
			setError(archived.error)
			return
		}
		shell.reload()
		navigate(homePath())
	}

	return (
		<Show
			when={project()}
			fallback={
				<Gone
					title={content.goneTitle.value}
					detail={content.goneDetail.value}
					backLabel={content.backHome.value}
					backHref={homePath()}
				/>
			}
		>
			{current => (
				<div class='flex h-full flex-col'>
					<PageHeader title={current().name} hint={content.title.value} />
					<PageScroll class='max-w-190 pt-6'>
						<section aria-labelledby='settings-general'>
							<h2 id='settings-general' class='text-fg pb-2 text-[15px] font-medium'>
								{content.general.value}
							</h2>
							<Field label={content.name.value} for='settings-name'>
								<input
									id='settings-name'
									value={name()}
									maxlength={120}
									spellcheck={false}
									class='border-line text-fg focus:border-fg h-8 w-full border bg-transparent px-2 text-[13px] outline-none'
									onInput={event => {
										setName(event.currentTarget.value)
										setSaved(false)
									}}
								/>
							</Field>
							<Field label={content.slug.value} for='settings-slug'>
								<span
									id='settings-slug'
									class='text-muted border-line inline-flex h-8 items-center border px-2 font-mono text-[12px]'
								>
									{current().slug}
								</span>
							</Field>
							<Field label={content.description.value} for='settings-description'>
								<textarea
									id='settings-description'
									value={description()}
									rows={2}
									class='border-line text-fg focus:border-fg w-full resize-y border bg-transparent p-2 text-[13px] outline-none'
									onInput={event => {
										setDescription(event.currentTarget.value)
										setSaved(false)
									}}
								/>
							</Field>
							<Show when={error()}>
								{failure => (
									<p role='alert' class='text-red pt-1 text-xs'>
										{content.errors[failure()].value}
									</p>
								)}
							</Show>
							<div class='flex items-center gap-2 pt-2'>
								<button
									type='button'
									class='bg-fg text-canvas inline-flex h-7.5 items-center px-2.5 text-[13px] hover:opacity-90 disabled:opacity-50'
									disabled={pending()}
									onClick={() => void save()}
								>
									{pending() ? content.saving.value : content.save.value}
								</button>
								<Show when={saved()}>
									<span role='status' class='text-muted font-mono text-[11px]'>
										{content.saved.value}
									</span>
								</Show>
							</div>
						</section>

						<section class='pt-8' aria-labelledby='settings-members'>
							<h2 id='settings-members' class='text-fg pb-1 text-[15px] font-medium'>
								{content.members.value}
							</h2>
							<p class='text-muted max-w-140 text-[13px] text-pretty'>{content.membersDetail.value}</p>
							<Show when={container.account}>
								{account => (
									<p class='text-muted pt-1 font-mono text-[11px]'>
										{content.localAccount({ name: account().current().name }).value}
									</p>
								)}
							</Show>
						</section>

						<section class='pt-8' aria-labelledby='settings-shares'>
							<h2 id='settings-shares' class='text-fg pb-1 text-[15px] font-medium'>
								{content.shareLinks.value}
							</h2>
							<p class='text-muted max-w-140 text-[13px] text-pretty'>{content.shareLinksDetail.value}</p>
						</section>

						<section class='pt-8' aria-labelledby='settings-sync'>
							<h2 id='settings-sync' class='text-fg pb-1 text-[15px] font-medium'>
								{content.sync.value}
							</h2>
							<p class='text-muted max-w-140 pb-2 text-[13px] text-pretty'>{content.syncDetail.value}</p>
							<div class='border-line flex flex-col gap-2 border p-3'>
								<Show when={syncStatus()} fallback={<p class='text-muted text-[13px]'>{content.working.value}</p>}>
									{status => (
										<>
											<Show
												when={status().isRepo}
												fallback={
													<div class='flex items-center gap-3'>
														<p class='text-muted flex-1 text-[13px]'>{content.notRepo.value}</p>
														<button
															type='button'
															class='border-line text-fg hover:bg-dim inline-flex h-7.5 items-center border px-2.5 text-[13px] disabled:opacity-50'
															disabled={syncPending() !== undefined}
															onClick={() => void runSync('init')}
														>
															{content.initialize.value}
														</button>
													</div>
												}
											>
												<div class='text-muted flex flex-wrap items-center gap-2 font-mono text-[11px]'>
													<span>{content.branch({ branch: status().branch ?? '—' }).value}</span>
													<span>·</span>
													<span>{status().dirty ? content.dirty.value : content.clean.value}</span>
													<Show when={status().ahead > 0}>
														<span>·</span>
														<span>{content.ahead({ count: String(status().ahead) }).value}</span>
													</Show>
													<Show when={status().behind > 0}>
														<span>·</span>
														<span>{content.behind({ count: String(status().behind) }).value}</span>
													</Show>
													<Show when={status().conflicts.length > 0}>
														<span class='text-red'>
															{content.conflicts({ count: String(status().conflicts.length) }).value}
														</span>
													</Show>
												</div>
												<div class='flex flex-wrap items-center gap-2'>
													<button
														type='button'
														class='border-line text-fg hover:bg-dim inline-flex h-7.5 items-center border px-2.5 text-[13px] disabled:opacity-50'
														disabled={syncPending() !== undefined}
														onClick={() => void runSync('pull')}
													>
														{content.pull.value}
													</button>
													<button
														type='button'
														class='border-line text-fg hover:bg-dim inline-flex h-7.5 items-center border px-2.5 text-[13px] disabled:opacity-50'
														disabled={syncPending() !== undefined}
														onClick={() => void runSync('push')}
													>
														{content.push.value}
													</button>
												</div>
												<div class='flex items-center gap-2'>
													<input
														aria-label={content.commitMessage.value}
														placeholder={content.commitPlaceholder.value}
														value={commitMessage()}
														class='border-line text-fg h-7.5 min-w-0 flex-1 border bg-transparent px-2 text-[13px] outline-none'
														onInput={event => setCommitMessage(event.currentTarget.value)}
													/>
													<button
														type='button'
														class='bg-fg text-canvas inline-flex h-7.5 items-center px-2.5 text-[13px] hover:opacity-90 disabled:opacity-50'
														disabled={syncPending() !== undefined}
														onClick={() => void runSync('commit')}
													>
														{content.commit.value}
													</button>
												</div>
											</Show>
											<Show when={syncMessage()}>
												<p role='status' class='text-muted font-mono text-[11px]'>
													{syncMessage()}
												</p>
											</Show>
											<Show when={syncError()}>
												<p role='alert' class='text-red text-xs'>
													{content.syncFailed.value}
												</p>
											</Show>
										</>
									)}
								</Show>
							</div>
						</section>

						<section class='pt-8' aria-labelledby='settings-danger'>
							<h2 id='settings-danger' class='text-fg pb-1 text-[15px] font-medium'>
								{content.dangerZone.value}
							</h2>
							<div class='border-edge-coral bg-tint-coral flex items-center gap-4 border p-3'>
								<div class='flex min-w-0 flex-1 flex-col'>
									<span class='text-fg text-[13px] font-medium'>{content.archiveTitle.value}</span>
									<span class='text-muted text-xs text-pretty'>{content.archiveDetail.value}</span>
								</div>
								<Show
									when={confirming()}
									fallback={
										<button
											type='button'
											class='border-edge-coral text-red hover:bg-canvas/40 inline-flex h-7.5 shrink-0 items-center border px-2.5 text-[13px]'
											onClick={() => void archive()}
										>
											{content.archive.value}
										</button>
									}
								>
									<div class='flex shrink-0 items-center gap-1.5'>
										<button
											type='button'
											class='text-muted hover:text-fg h-7.5 px-2 text-[13px]'
											disabled={archiving()}
											onClick={() => setConfirming(false)}
										>
											{content.keep.value}
										</button>
										<button
											type='button'
											class='bg-red text-canvas inline-flex h-7.5 items-center px-2.5 text-[13px] hover:opacity-90 disabled:opacity-50'
											disabled={archiving()}
											onClick={() => void archive()}
										>
											{archiving() ? content.archiving.value : content.confirmArchive.value}
										</button>
									</div>
								</Show>
							</div>
						</section>
					</PageScroll>
				</div>
			)}
		</Show>
	)
}

export { SettingsPage }
