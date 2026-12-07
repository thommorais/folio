import { Skeleton } from '@journ/bloom-solid/skeleton'
import { For } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'

const WIDTHS = [
	[180, 64],
	[140, 60],
	[200, 60],
	[120, 60],
	[170, 60],
	[150, 60],
	[190, 60],
	[130, 60],
] as const

const RowSkeleton = (props: { readonly rows?: number; readonly class?: string }) => {
	const content = useIntlayer('states')

	return (
		<div aria-busy='true' aria-label={content.loading.value} class={props.class}>
			<For each={WIDTHS.slice(0, props.rows ?? WIDTHS.length)}>
				{widths => (
					<div class='border-line flex h-[46px] items-center gap-2.5 border-b px-3'>
						<Skeleton class='bg-dim size-3.5 shrink-0' />
						<Skeleton class='bg-dim h-2.5' style={{ width: `${widths[0]}px` }} />
						<Skeleton class='bg-dim h-2.5' style={{ width: `${widths[1]}px` }} />
					</div>
				)}
			</For>
		</div>
	)
}

export { RowSkeleton }
