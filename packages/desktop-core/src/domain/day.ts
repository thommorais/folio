const dayOf = (date: Date): string => date.toISOString().slice(0, 10)

const formatDay = (date: Date, options: { readonly year: boolean } = { year: true }): string =>
	new Intl.DateTimeFormat('en-GB', {
		day: 'numeric',
		month: 'short',
		...(options.year ? { year: 'numeric' } : {}),
		timeZone: 'UTC',
	}).format(date)

export { dayOf, formatDay }
