import type { SearchHit, SearchKind } from '@thom/desktop-core/domain/search'
import type { SearchPort } from '@thom/desktop-core/ports/search'
import { ok } from '@thom/safe-return'
import { DEMO_DECISIONS } from './decisions'
import { DEMO_ENTRIES } from './entries'
import { DEMO_KNOWLEDGE } from './knowledge'
import { DEMO_PLANS } from './plans'
import { DEMO_TICKETS } from './tickets'

const snippetOf = (text: string, needle: string): string => {
	const lower = text.toLowerCase()
	const at = lower.indexOf(needle)
	const start = Math.max(0, at - 40)
	return text
		.slice(start, start + 140)
		.replace(/\s+/g, ' ')
		.trim()
}

const hit = (
	kind: SearchKind,
	id: string,
	slug: string | undefined,
	title: string,
	text: string,
	needle: string,
	project?: string,
): SearchHit => ({
	kind,
	id,
	...(project ? { projectSlug: project } : {}),
	...(slug ? { slug } : {}),
	title,
	snippet: snippetOf(text, needle),
})

const createFixtureSearch = (): SearchPort => ({
	query: async (text, { project, kind }) => {
		const needle = text.trim().toLowerCase()
		if (needle === '') return ok([])
		const hits: SearchHit[] = []
		const wanted = (candidate: SearchKind) => kind === undefined || kind === candidate
		const inProject = (candidate: string) => project === undefined || candidate === project

		for (const ticket of DEMO_TICKETS) {
			if (!wanted('ticket') || !inProject(ticket.projectId)) continue
			const body = `${ticket.title} ${ticket.body} ${ticket.note}`.toLowerCase()
			if (body.includes(needle)) {
				hits.push(hit('ticket', ticket.id, ticket.slug, ticket.title, body, needle, ticket.projectId))
			}
		}
		for (const plan of DEMO_PLANS) {
			if (!wanted('plan') || !inProject(plan.projectId)) continue
			const body = `${plan.title} ${plan.goal}`.toLowerCase()
			if (body.includes(needle)) hits.push(hit('plan', plan.id, plan.slug, plan.title, body, needle, plan.projectId))
		}
		for (const decision of DEMO_DECISIONS) {
			if (!wanted('decision') || !inProject(decision.projectId)) continue
			const body = `${decision.title} ${decision.context} ${decision.why}`.toLowerCase()
			if (body.includes(needle)) {
				hits.push(hit('decision', decision.id, decision.slug, decision.title, body, needle, decision.projectId))
			}
		}
		for (const entry of DEMO_ENTRIES) {
			if (!wanted(entry.kind) || !inProject(entry.projectId)) continue
			const body = `${entry.title} ${entry.body}`.toLowerCase()
			if (body.includes(needle))
				hits.push(hit(entry.kind, entry.id, entry.slug, entry.title, body, needle, entry.projectId))
		}
		for (const note of DEMO_KNOWLEDGE) {
			if (!wanted('knowledge')) continue
			const body = `${note.title} ${note.body}`.toLowerCase()
			if (body.includes(needle)) hits.push(hit('knowledge', note.id, note.slug, note.title, body, needle))
		}
		return ok(
			hits.sort((left, right) => left.title.toLowerCase().indexOf(needle) - right.title.toLowerCase().indexOf(needle)),
		)
	},
})

export { createFixtureSearch }
