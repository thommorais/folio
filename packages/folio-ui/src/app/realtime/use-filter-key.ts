import { useEffect, useState } from 'react'

const FILTER_DEBOUNCE_MS = 300

const stable = (value: unknown): unknown => {
	if (Array.isArray(value)) return value.map(stable)

	if (value === null || typeof value !== 'object') return value

	return Object.fromEntries(
		Object.entries(value as Record<string, unknown>)
			.filter(([, entry]) => entry !== undefined)
			.sort(([left], [right]) => (left < right ? -1 : 1))
			.map(([key, entry]) => [key, stable(entry)]),
	)
}

const filterKey = (filter: unknown): string => JSON.stringify(stable(filter ?? {}))

const useFilterKey = (filter: unknown): string => filterKey(filter)

const useDebouncedFilterKey = (filter: unknown, delay: number): string => {
	const key = filterKey(filter)
	const [settled, setSettled] = useState(key)

	useEffect(() => {
		const timer = setTimeout(() => {
			setSettled(key)
		}, delay)

		return () => {
			clearTimeout(timer)
		}
	}, [key, delay])

	return settled
}

export { FILTER_DEBOUNCE_MS, filterKey, useDebouncedFilterKey, useFilterKey }
