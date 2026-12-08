import { type NavigateOptions, useLocation, useSearchParams } from '@solidjs/router'

const useFocusParam = () => {
	const location = useLocation()
	const [, setSearch] = useSearchParams()
	const focus = (): string | undefined => new URLSearchParams(location.search).get('focus') || undefined
	const setFocus = (slug: string | undefined, options?: Partial<NavigateOptions>) => setSearch({ focus: slug }, options)

	return { focus, setFocus }
}

export { useFocusParam }
