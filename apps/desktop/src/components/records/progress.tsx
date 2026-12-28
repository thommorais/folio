import type { Progress } from '@thom/desktop-core/domain/ticket'
import { useIntlayer } from 'solid-intlayer'
import { cn } from 'tailwind-variants'

const ProgressMeter = (props: { readonly progress: Progress; readonly barClass?: string }) => {
	const content = useIntlayer('records')
	const ratio = () => (props.progress.total === 0 ? 0 : props.progress.done / props.progress.total)

	return (
		<span
			class='flex items-center gap-2'
			role='img'
			aria-label={`${props.progress.done}/${props.progress.total} ${content.progress.value}`}
		>
			<span class={cn('bg-track rounded-full relative h-[3px] w-12', props.barClass)}>
				<span class='bg-indigo absolute inset-y-0 left-0 rounded-full' style={{ width: `${ratio() * 100}%` }} />
			</span>
			<span class='text-muted font-mono text-[11px]'>
				{props.progress.done}/{props.progress.total}
			</span>
		</span>
	)
}

export { ProgressMeter }
