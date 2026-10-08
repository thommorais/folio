import type { Issue } from './issue'

type Scope = {
	readonly parentId?: string
	readonly tags?: readonly string[]
}

const inScope = (issue: Issue, { parentId, tags }: Scope): boolean => {
	if (parentId !== undefined && issue.parentId !== parentId) return false
	if (!tags || tags.length === 0) return true

	const have = new Set(issue.tags.map(tag => tag.toLowerCase()))

	return tags.every(tag => have.has(tag.toLowerCase()))
}

export { inScope }
