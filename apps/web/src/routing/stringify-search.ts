import { defaultStringifySearch } from '@tanstack/react-router'

export const stringifySearch = (search: Record<string, unknown>): string =>
	defaultStringifySearch(search).replaceAll('%2C', ',')
