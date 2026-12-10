import type { Knowledge } from '@thom/desktop-core/domain/knowledge'
import { KnowledgeError, type KnowledgePort } from '@thom/desktop-core/ports/knowledge'
import { err, ok } from '@thom/safe-return'
import { hoursBefore } from './clock'
import { freeSlug, slugOf } from './slug'

const note = (seed: {
	readonly slug: string
	readonly title: string
	readonly body: string
	readonly tags?: readonly string[]
	readonly symptom?: string
	readonly errors?: readonly string[]
	readonly cause?: string
	readonly fix?: string
	readonly verification?: string
	readonly source?: string
	readonly hoursAgo: number
}): Knowledge => ({
	id: seed.slug,
	slug: seed.slug,
	title: seed.title,
	body: seed.body,
	symptom: seed.symptom ?? '',
	errors: seed.errors ?? [],
	cause: seed.cause ?? '',
	fix: seed.fix ?? '',
	verification: seed.verification ?? '',
	source: seed.source ?? '',
	createdBy: 'demo',
	tags: seed.tags ?? [],
	createdAt: hoursBefore(seed.hoursAgo + 96),
	updatedAt: hoursBefore(seed.hoursAgo),
})

const DEMO_KNOWLEDGE: readonly Knowledge[] = [
	note({
		slug: 'stitch-branch-conflicts',
		title: 'Stitch branch conflicts',
		body: 'A matter branch lands with a different snapshot id than the ones it stitches.',
		tags: ['bug', 'scenarios'],
		symptom: 'The builder stops at "cannot stitch: snapshot mismatch".',
		errors: ['cannot stitch: snapshot mismatch (expected 8f, got 3a)', 'warn: retrying layout pass'],
		cause: 'The branch was created from a stale base, so its snapshot id belongs to the parent scene.',
		fix: 'Re-derive the branch from the current base, then rebase the marks.',
		verification: 'Run the builder on a scene with one stale branch. It stitches once and logs no warning.',
		source: 'Resolved in scenarios/stitch-branch-conflicts.',
		hoursAgo: 40,
	}),
	note({
		slug: 'tree-expansion-state',
		title: 'Tree expansion state',
		body: 'Expansion is per project and keyed by ticket id, never by slug, so renames keep the tree open.',
		tags: ['ui', 'tree'],
		hoursAgo: 12,
	}),
]

const createFixtureKnowledge = (seed: readonly Knowledge[] = DEMO_KNOWLEDGE): KnowledgePort => {
	let notes = seed

	return {
		list: async () => ok(notes),
		get: async reference => {
			const found = notes.find(item => item.slug === reference || item.id === reference)
			return found ? ok(found) : err(KnowledgeError.NotFound)
		},
		create: async draft => {
			const title = draft.title.trim()
			const base = slugOf(title)
			if (base === '') return err(KnowledgeError.Invalid)
			const slug = freeSlug(base, new Set(notes.map(note => note.slug)))
			const now = new Date()
			const created: Knowledge = {
				id: slug,
				slug,
				title,
				body: draft.body.trim(),
				symptom: '',
				errors: [],
				cause: '',
				fix: '',
				verification: '',
				source: '',
				createdBy: 'demo',
				tags: draft.tags,
				createdAt: now,
				updatedAt: now,
			}
			notes = [created, ...notes]
			return ok(created)
		},
		update: async (reference, draft) => {
			const found = notes.find(item => item.slug === reference || item.id === reference)
			if (found === undefined) return err(KnowledgeError.NotFound)
			const title = draft.title.trim()
			if (title === '') return err(KnowledgeError.Invalid)
			const next: Knowledge = {
				...found,
				title,
				body: draft.body.trim(),
				tags: draft.tags,
				updatedAt: new Date(),
			}
			notes = notes.map(item => (item.id === found.id ? next : item))
			return ok(next)
		},
	}
}

export { createFixtureKnowledge, DEMO_KNOWLEDGE }
