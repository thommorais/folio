import { Heading as BloomHeading, type HeadingProps } from '@journ/bloom/heading'
import { cn } from '@thom/libs/cn'

const Heading = ({ className, ...props }: Omit<HeadingProps, 'size'>) => (
	<BloomHeading
		{...props}
		className={cn('text-foreground font-serif text-xl font-normal tracking-normal', className)}
	/>
)

export { Heading }
