import { Search } from 'lucide-react'
import { useSearchStore } from '@thom/folio-ui/app/search-store'

const OpenSearchButton = () => {
	const setOpen = useSearchStore(state => state.setOpen)

	return (
		<button
			type='button'
			onClick={() => setOpen(true)}
			className='group/search text-muted-foreground hover:text-foreground relative flex w-full cursor-pointer items-center justify-start gap-2 text-sm font-normal transition-colors md:w-40 md:min-w-[250px] lg:w-64'
		>
			<Search size={18} />
			<span>Find anything…</span>
			<kbd className='bg-accent border-border pointer-events-none absolute top-0 right-0 hidden h-5 items-center gap-1 border px-1.5 text-[10px] font-medium select-none sm:flex'>
				<span className='text-xs'>⌘</span>K
			</kbd>
		</button>
	)
}

export { OpenSearchButton }
