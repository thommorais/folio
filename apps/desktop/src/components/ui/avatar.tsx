import { cn } from 'tailwind-variants'

const Avatar = (props: { readonly initials: string; readonly class?: string }) => (
	<span
		aria-hidden='true'
		class={cn(
			'bg-wash-pending text-text-pending font-semibold inline-flex size-5 shrink-0 items-center justify-center rounded-full text-[9px]',
			props.class,
		)}
	>
		{props.initials}
	</span>
)

export { Avatar }
