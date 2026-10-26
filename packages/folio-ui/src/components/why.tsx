import { Tooltip } from '@journ/bloom/tooltip'

type Props = {
	readonly reason: string | undefined
	readonly children: React.ReactNode
}

// A disabled button swallows pointer events, so the hover has to land on a
// wrapper. The wrapper is focusable so a keyboard user reaches the reason too.
const Why = ({ reason, children }: Props) => {
	if (reason === undefined) return <>{children}</>

	return (
		<Tooltip.Provider>
			<Tooltip.Root delayDuration={200}>
				<Tooltip.Trigger asChild>
					<span tabIndex={0} className='inline-flex cursor-not-allowed'>
						{children}
					</span>
				</Tooltip.Trigger>
				<Tooltip.Content side='top'>{reason}</Tooltip.Content>
			</Tooltip.Root>
		</Tooltip.Provider>
	)
}

export { Why }
