type IconProps = {
	readonly svg: string
	readonly class?: string
	readonly label?: string
}

const Icon = (props: IconProps) => (
	<span
		class={`inline-flex shrink-0 [&>svg]:size-full ${props.class ?? 'size-4'}`}
		role={props.label ? 'img' : undefined}
		aria-label={props.label}
		aria-hidden={props.label ? undefined : 'true'}
		innerHTML={props.svg}
	/>
)

export { Icon }
