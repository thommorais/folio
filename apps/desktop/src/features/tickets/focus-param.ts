import { type NavigateOptions, useLocation, useSearchParams } from '@solidjs/router'
import { ticketPath } from '_/app/route-paths'

const useFocusParam = () => {
	const location = useLocation()
	const [, setSearch] = useSearchParams()
	const param = (name: string): string | undefined => new URLSearchParams(location.search).get(name) || undefined
	const focus = (): string | undefined => param('focus')
	const setFocus = (slug: string | undefined, options?: Partial<NavigateOptions>) => setSearch({ focus: slug }, options)
	const hrefOf = (project: string, ticket: string): string => {
		const path = ticketPath(project, ticket, focus())
		return param('view') === 'board' ? `${path}${path.includes('?') ? '&' : '?'}view=board` : path
	}

	return { focus, setFocus, hrefOf }
}

export { useFocusParam }
