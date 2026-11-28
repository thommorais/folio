import { Badge as BloomBadge, type BadgeProps as BloomBadgeProps } from '@journ/bloom/badge'
import { cn } from '@thom/libs/cn'

type BadgeColor = 'neutral' | 'muted' | 'active' | 'destructive' | 'sky' | 'mint'

type BadgeProps = Omit<BloomBadgeProps, 'tone'> & { readonly color?: BadgeColor }

const tones = {
	neutral: { tone: 'neutral', className: 'bg-accent text-foreground dark:bg-accent dark:text-foreground' },
	muted: { tone: 'neutral', className: 'bg-accent text-dim dark:bg-accent dark:text-dim' },
	active: { tone: 'ink', className: 'bg-foreground text-background' },
	destructive: { tone: 'coral', className: 'bg-destructive/10 text-destructive dark:text-destructive' },
	sky: { tone: 'sky', className: '' },
	mint: { tone: 'mint', className: '' },
} as const satisfies Record<BadgeColor, { tone: BloomBadgeProps['tone']; className: string }>

const Badge = ({ color = 'muted', className, ...props }: BadgeProps) => (
	<BloomBadge
		{...props}
		tone={tones[color].tone}
		className={cn(
			'h-5 shrink-0 gap-1.5 rounded-none px-2 py-0 font-sans text-[11px] leading-none font-normal whitespace-nowrap normal-nums',
			tones[color].className,
			className,
		)}
	/>
)

export { Badge }
export type { BadgeColor, BadgeProps }
