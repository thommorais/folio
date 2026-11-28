import { CommandPalette } from '@journ/bloom/command-palette'
import { useSearchStore } from '@thom/folio-ui/app/search-store'
import { useHotkeys } from 'react-hotkeys-hook'
import { Search } from './search'
import { SearchFooter } from './search-footer'

const SearchModal = () => {
	const { isOpen, setOpen } = useSearchStore()

	useHotkeys('meta+k', () => setOpen(), { enableOnFormTags: true })

	return (
		<CommandPalette.Root open={isOpen} onOpenChange={setOpen} shortcut=''>
			<CommandPalette.Content
				title='Search'
				className='m-0 h-130 w-[96dvw] max-w-full border-none bg-transparent p-0 md:max-w-185'
			>
				{isOpen && (
					<>
						<Search />
						<SearchFooter />
					</>
				)}
			</CommandPalette.Content>
		</CommandPalette.Root>
	)
}

export { SearchModal }
