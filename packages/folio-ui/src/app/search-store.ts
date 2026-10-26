import { create } from '@thom/folio-ui/lib/store'

type SearchState = {
	isOpen: boolean
	setOpen: (open?: boolean) => void
}

const useSearchStore = create<SearchState>()(set => ({
	isOpen: false,
	setOpen: open => set(state => ({ isOpen: open ?? !state.isOpen })),
}))

export { useSearchStore }
