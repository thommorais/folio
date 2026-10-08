import { Tooltip } from '@thom/ui/tooltip'

type Props = {
	readonly reason: string | undefined
	readonly children: React.ReactNode
}

// A disabled button swallows pointer events, so the hover has to land on a
// wrapper. The wrapper is focusable so a keyboard user reaches the reason too.
const Why = ({ reason, children }: Props) => {
	if (reason === undefined) return <>{children}</>

	return (
		<Tooltip content={reason}>
			<span tabIndex={0} className='inline-flex cursor-not-allowed'>
				{children}
			</span>
		</Tooltip>
	)
}

export { Why }
