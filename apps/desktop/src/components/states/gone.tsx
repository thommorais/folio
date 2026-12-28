import { ArrowLeft, FileX } from '_/assets/phosphor'
import { Icon } from '_/components/icon'

type GoneProps = {
	readonly title: string
	readonly detail: string
	readonly backLabel: string
	readonly backHref: string
}

const Gone = (props: GoneProps) => (
	<div class='flex h-full flex-col items-center justify-center gap-2 px-8 text-center'>
		<Icon svg={FileX} class='text-muted mb-2 size-5' />
		<h2 class='text-strong text-[15px] font-semibold'>{props.title}</h2>
		<p class='text-muted max-w-60 text-xs text-pretty'>{props.detail}</p>
		<a
			href={props.backHref}
			class='border-edge bg-raised text-fg hover:bg-dim mt-2 inline-flex h-7.5 items-center gap-1.5 rounded-[5px] border px-2.5 text-[13px]'
		>
			<Icon svg={ArrowLeft} class='size-3.5' />
			{props.backLabel}
		</a>
	</div>
)

export { Gone }
