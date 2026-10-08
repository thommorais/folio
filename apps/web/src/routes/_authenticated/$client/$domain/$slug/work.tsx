import { createFileRoute, redirect } from '@tanstack/react-router'
import { LIST, restoreFilters } from '_/routing/list-filters'
import { Work } from '_/pages/work'

export const Route = createFileRoute('/_authenticated/$client/$domain/$slug/work')({
	beforeLoad: ({ search, cause, params }) => {
		if (cause !== 'enter') return
		const restored = restoreFilters(LIST.WORK, search)
		if (restored) throw redirect({ to: '/$client/$domain/$slug/work', params, search: restored })
	},
	component: Work,
})
