type Knowledge = {
	readonly id: string
	readonly slug: string
	readonly title: string
	readonly body: string
	readonly symptom: string
	readonly errors: readonly string[]
	readonly cause: string
	readonly fix: string
	readonly verification: string
	readonly source: string
	readonly createdBy: string
	readonly tags: readonly string[]
	readonly createdAt: Date
	readonly updatedAt: Date
}

const hasBugWriteup = (note: Knowledge): boolean =>
	[note.symptom, note.cause, note.fix, note.verification, note.source].some(field => field.trim() !== '') ||
	note.errors.length > 0

const knowledgeExcerpt = (note: Knowledge): string => {
	const first = note.body.split('\n').find(line => line.trim() !== '') ?? ''
	return first.replace(/^\s*#+\s*/, '').trim()
}

export { hasBugWriteup, knowledgeExcerpt }
export type { Knowledge }
