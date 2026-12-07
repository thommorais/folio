const slugOf = (text: string): string =>
	text
		.toLowerCase()
		.replace(/[^a-z0-9]+/g, '-')
		.replace(/^-+|-+$/g, '')

const freeSlug = (base: string, taken: ReadonlySet<string>): string => {
	let slug = base
	for (let suffix = 2; taken.has(slug); suffix += 1) slug = `${base}-${suffix}`
	return slug
}

export { freeSlug, slugOf }
