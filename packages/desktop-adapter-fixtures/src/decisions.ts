import type { Decision } from '@thom/desktop-core/domain/decision'
import { DecisionsError, type DecisionsPort } from '@thom/desktop-core/ports/decisions'
import { err, ok } from '@thom/safe-return'
import { hoursBefore } from './clock'

const decision = (seed: {
	readonly number: number
	readonly slug: string
	readonly title: string
	readonly context: string
	readonly status: Decision['status']
	readonly project?: string
	readonly ticket?: string
	readonly chosen?: string
	readonly outcome?: string
	readonly why?: string
	readonly drivers?: readonly string[]
	readonly options?: Decision['options']
	readonly supersedes?: string
	readonly hoursAgo: number
}): Decision => ({
	id: `adr-${seed.number}`,
	projectId: seed.project ?? 'folio',
	number: seed.number,
	reference: `ADR-${String(seed.number).padStart(4, '0')}`,
	slug: seed.slug,
	title: seed.title,
	context: seed.context,
	drivers: seed.drivers ?? [],
	options: seed.options ?? [],
	chosen: seed.chosen ?? '',
	outcome: seed.outcome ?? '',
	why: seed.why ?? '',
	positive: [],
	negative: [],
	links: [],
	status: seed.status,
	version: seed.status === 'proposed' ? 1 : 2,
	...(seed.ticket ? { ticketId: seed.ticket } : {}),
	questionId: '',
	...(seed.supersedes ? { supersedes: seed.supersedes } : {}),
	...(seed.status === 'accepted' ? { decidedAt: hoursBefore(seed.hoursAgo) } : {}),
	createdBy: 'demo',
	createdAt: hoursBefore(seed.hoursAgo + 48),
	updatedAt: hoursBefore(seed.hoursAgo),
})

const DEMO_DECISIONS: readonly Decision[] = [
	decision({
		number: 1,
		slug: 'markdown-as-storage',
		title: 'Markdown is the only storage',
		context: 'Every record has to live in the project repo and survive without a server.',
		status: 'accepted',
		drivers: ['Works offline', 'Git is the sync', 'Humans can read the diff'],
		options: [
			{
				key: 'markdown',
				text: 'Markdown with YAML frontmatter.',
				pros: ['Readable in any editor', 'Diffs in review'],
				cons: ['No indexes without a parse'],
			},
			{
				key: 'sqlite',
				text: 'A SQLite database in the repo.',
				pros: ['Fast queries'],
				cons: ['Binary in git', 'Merge conflicts are opaque'],
			},
		],
		chosen: 'markdown',
		outcome: 'Each record is a file under projects/:subject/.',
		why: 'Agents and humans read the same bytes, and the workspace moves with git clone.',
		hoursAgo: 500,
	}),
	decision({
		number: 2,
		slug: 'search-ranks-titles',
		title: 'Search ranks titles over bodies',
		context: 'A query for "tree" returns a hundred logs before the one ticket called Tree.',
		status: 'proposed',
		ticket: 'search-ranking-ignores-recency',
		drivers: ['Title matches are intent', 'Recency breaks ties'],
		options: [
			{
				key: 'title-first',
				text: 'Score the title, then the body, then sort by recency.',
				pros: ['Cheap', 'Predictable'],
				cons: ['Ignores edits'],
			},
			{
				key: 'fts5',
				text: 'Build an FTS5 index with weights.',
				pros: ['Proper ranking'],
				cons: ['Needs an index in the workspace'],
			},
		],
		hoursAgo: 6,
	}),
	decision({
		number: 3,
		slug: 'no-local-server',
		title: 'No local server',
		context: 'The desktop app talks to the files directly.',
		status: 'rejected',
		hoursAgo: 200,
	}),
]

const createFixtureDecisions = (seed: readonly Decision[] = DEMO_DECISIONS): DecisionsPort => {
	let decisions = seed

	return {
		list: async (project, { status }) =>
			ok(decisions.filter(item => item.projectId === project && (status === undefined || item.status === status))),
		get: async (project, number) => {
			const found = decisions.find(item => item.projectId === project && item.number === number)
			return found ? ok(found) : err(DecisionsError.NotFound)
		},
		versions: async (project, number) => {
			const found = decisions.find(item => item.projectId === project && item.number === number)
			if (!found) return err(DecisionsError.NotFound)
			if (found.version <= 1) return ok([])
			return ok([
				{
					...found,
					version: 1,
					status: 'proposed',
					decidedAt: undefined,
					updatedAt: found.createdAt,
				},
			])
		},
		revise: async (project, number, draft) => {
			const found = decisions.find(item => item.projectId === project && item.number === number)
			if (!found) return err(DecisionsError.NotFound)
			const next = {
				...found,
				title: draft.title,
				context: draft.context,
				drivers: draft.drivers ?? found.drivers,
				options: (draft.options ?? found.options).map(option => ({
					key: option.key,
					text: option.text,
					pros: option.pros ?? [],
					cons: option.cons ?? [],
				})),
				chosen: draft.chosen,
				outcome: draft.outcome,
				why: draft.why,
				positive: draft.positive ?? found.positive,
				negative: draft.negative ?? found.negative,
				links: draft.links ?? found.links,
				version: found.version + 1,
				updatedAt: new Date(),
			}
			decisions = decisions.map(item => (item.id === found.id ? next : item))
			return ok(next)
		},
		setStatus: async (project, number, action) => {
			const found = decisions.find(item => item.projectId === project && item.number === number)
			if (!found) return err(DecisionsError.NotFound)
			const next =
				action === 'accept'
					? 'accepted'
					: action === 'reject'
						? 'rejected'
						: action === 'deprecate'
							? 'deprecated'
							: undefined
			if (next === undefined) return err(DecisionsError.Unavailable)
			if (found.status !== 'proposed' && !(action === 'deprecate' && found.status === 'accepted')) {
				return err(DecisionsError.Conflict)
			}
			const saved: Decision = { ...found, status: next, updatedAt: new Date(), version: found.version + 1 }
			decisions = decisions.map(item => (item.id === saved.id ? saved : item))
			return ok(saved)
		},
	}
}

export { createFixtureDecisions, DEMO_DECISIONS }
