import { Tabs } from '@journ/bloom-solid/tabs'
import type { ComponentProps } from 'solid-js'
import { cn } from 'tailwind-variants'

const List = (props: ComponentProps<typeof Tabs.List>) => (
	<Tabs.List {...props} class={cn('bg-dim h-auto w-auto gap-0.5 p-0.5 dark:bg-dim', props.class)} />
)

const Trigger = (props: ComponentProps<typeof Tabs.Trigger>) => (
	<Tabs.Trigger
		{...props}
		class={cn(
			'text-muted flex-none data-[state=active]:bg-canvas data-[state=active]:text-fg dark:data-[state=active]:bg-canvas border-b-[1.5px] border-transparent px-2.5 py-1 text-[13px]/5 font-normal whitespace-nowrap data-[state=active]:border-fg data-[state=active]:font-medium sm:py-1 sm:text-[13px]/5',
			props.class,
		)}
	/>
)

const Segmented = { Root: Tabs.Root, List, Trigger, Content: Tabs.Content }

export { Segmented }
