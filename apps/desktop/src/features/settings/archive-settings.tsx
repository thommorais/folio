import { createSignal, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { useNavigate } from '@solidjs/router'
import { homePath } from '_/app/route-paths'
import { useArchiveProject } from './use-settings'

const ArchiveSettings = (props: { slug: string }) => {
	const content = useIntlayer('settings')
	const navigate = useNavigate()
	const [confirming, setConfirming] = createSignal(false)
	const operation = useArchiveProject(() => navigate(homePath()))
	const archive = () => {
		if (confirming()) operation.run(props.slug)
		else setConfirming(true)
	}
	return (
		<section class='pt-8' aria-labelledby='settings-danger'>
			<h2 id='settings-danger' class='text-strong pb-1 text-[15px] font-medium'>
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
							onClick={archive}
						>
							{content.archive.value}
						</button>
					}
				>
					<div class='flex shrink-0 items-center gap-1.5'>
						<button
							type='button'
							class='text-muted hover:text-fg h-7.5 px-2 text-[13px]'
							disabled={operation.pending()}
							onClick={() => setConfirming(false)}
						>
							{content.keep.value}
						</button>
						<button
							type='button'
							class='bg-red text-on-fg inline-flex h-7.5 items-center px-2.5 text-[13px] hover:opacity-90 disabled:opacity-50'
							disabled={operation.pending()}
							onClick={archive}
						>
							{operation.pending() ? content.archiving.value : content.confirmArchive.value}
						</button>
					</div>
				</Show>
			</div>
			<Show when={operation.error()}>
				{failure => (
					<p role='alert' class='text-red text-xs'>
						{content.errors[failure()].value}
					</p>
				)}
			</Show>
		</section>
	)
}
export { ArchiveSettings }
