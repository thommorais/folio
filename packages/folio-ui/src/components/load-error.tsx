import { useRetry } from '@thom/folio-ui/app/use-retry'

const LoadError = ({ message }: { readonly message: string }) => {
	const retry = useRetry()

	return (
		<div className='text-destructive flex flex-wrap items-center gap-3 text-sm'>
			<span>{message}</span>
			<button
				type='button'
				onClick={retry}
				className='text-foreground border-border hover:bg-accent/40 active:bg-accent/60 h-7 border px-2 text-xs transition-colors'
			>
				Retry
			</button>
		</div>
	)
}

export { LoadError }
