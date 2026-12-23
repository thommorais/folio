const SelectHint = (props: { readonly text: string }) => (
	<div class='flex min-w-0 flex-1 items-center justify-center px-8'>
		<p class='text-muted text-[13px]'>{props.text}</p>
	</div>
)

export { SelectHint }
