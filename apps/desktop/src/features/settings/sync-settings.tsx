import { createSignal, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { useWorkspaceSync } from './use-settings'

const SyncSettings = () => {
	const content = useIntlayer('settings')
	const [commitMessage, setCommitMessage] = createSignal('')
	const sync = useWorkspaceSync(() => setCommitMessage(''))
	return (
		<section class='pt-8' aria-labelledby='settings-sync'>
			<h2 id='settings-sync' class='text-strong pb-1 text-[15px] font-medium'>
				{content.sync.value}
			</h2>
			<p class='text-muted max-w-140 pb-2 text-[13px] text-pretty'>{content.syncDetail.value}</p>
			<div class='border-line flex flex-col gap-2 border p-3'>
				<Show
					when={sync.status()}
					fallback={
						<Show when={sync.error()} fallback={<p class='text-muted text-[13px]'>{content.working.value}</p>}>
							<p role='alert'>{content.syncFailed.value}</p>
							<button type='button' onClick={sync.refresh}>
								{content.retry.value}
							</button>
						</Show>
					}
				>
					{status => (
						<>
							<Show
								when={status().isRepo}
								fallback={
									<div class='flex items-center gap-3'>
										<p class='text-muted flex-1 text-[13px]'>{content.notRepo.value}</p>
										<button
											type='button'
											class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7.5 items-center rounded-[5px] border px-2.5 text-[13px] disabled:opacity-50'
											disabled={sync.pending()}
											onClick={() => sync.run('init', commitMessage())}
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
											{status().conflicts.length === 1
												? content.oneConflict.value
												: content.conflicts({ count: String(status().conflicts.length) }).value}
										</span>
									</Show>
								</div>
								<div class='flex flex-wrap items-center gap-2'>
									<button
										type='button'
										class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7.5 items-center rounded-[5px] border px-2.5 text-[13px] disabled:opacity-50'
										disabled={sync.pending()}
										onClick={() => sync.run('pull', commitMessage())}
									>
										{content.pull.value}
									</button>
									<button
										type='button'
										class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7.5 items-center rounded-[5px] border px-2.5 text-[13px] disabled:opacity-50'
										disabled={sync.pending()}
										onClick={() => sync.run('push', commitMessage())}
									>
										{content.push.value}
									</button>
								</div>
								<div class='flex items-center gap-2'>
									<input
										aria-label={content.commitMessage.value}
										placeholder={content.commitPlaceholder.value}
										value={commitMessage()}
										class='border-field text-fg h-7.5 min-w-0 flex-1 border bg-transparent px-2 text-[13px]'
										onInput={event => setCommitMessage(event.currentTarget.value)}
									/>
									<button
										type='button'
										class='folio-primary inline-flex h-7.5 items-center px-2.5 text-[13px] hover:opacity-90 disabled:opacity-50'
										disabled={sync.pending()}
										onClick={() => sync.run('commit', commitMessage())}
									>
										{content.commit.value}
									</button>
								</div>
							</Show>
							<Show when={sync.message()}>
								<p role='status' class='text-muted font-mono text-[11px]'>
									{sync.message()}
								</p>
							</Show>
							<Show when={sync.error()}>
								<p role='alert' class='text-red text-xs'>
									{content.syncFailed.value}
								</p>
							</Show>
						</>
					)}
				</Show>
			</div>
		</section>
	)
}
export { SyncSettings }
