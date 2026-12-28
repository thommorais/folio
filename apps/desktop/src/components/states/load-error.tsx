import { useIntlayer } from 'solid-intlayer'
import { cn } from 'tailwind-variants'
import { WarningCircle as CircleExclamationPoint, ArrowClockwise as RefreshCw } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { Button } from '_/components/ui/button'

type LoadErrorProps = {
	readonly message: string
	readonly onRetry: () => void
	readonly class?: string
}

const LoadError = (props: LoadErrorProps) => {
	const content = useIntlayer('states')

	return (
		<div
			role='alert'
			class={cn(
				'border-edge-coral bg-tint-coral rounded-md flex items-center gap-2.5 border py-2.5 pr-2.5 pl-3',
				props.class,
			)}
		>
			<Icon svg={CircleExclamationPoint} class='text-red size-3.5' />
			<p class='text-fg flex-1 text-[13px]'>{props.message}</p>
			<Button tone='outline' class='bg-canvas/40' onClick={() => props.onRetry()}>
				<Icon svg={RefreshCw} />
				{content.retry.value}
			</Button>
		</div>
	)
}

export { LoadError }
