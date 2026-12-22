const dayOf = (date: Date): string => date.toISOString().slice(0, 10)

const localDay = (date: Date): string =>
	[
		String(date.getFullYear()).padStart(4, '0'),
		String(date.getMonth() + 1).padStart(2, '0'),
		String(date.getDate()).padStart(2, '0'),
	].join('-')

const formatDay = (date: Date, options: { readonly year: boolean } = { year: true }): string =>
	new Intl.DateTimeFormat('en-GB', {
		day: 'numeric',
		month: 'short',
		...(options.year ? { year: 'numeric' } : {}),
		timeZone: 'UTC',
	}).format(date)

export { dayOf, formatDay, localDay }
