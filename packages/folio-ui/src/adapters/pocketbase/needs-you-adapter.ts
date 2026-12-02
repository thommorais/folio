import type { IssueStatus } from '@thom/folio-domain/core/domain/issue'
import type { FeedTicket, NeedsYouSources, ProjectScope } from '@thom/folio-domain/core/domain/needs-you'
import type { FeedbackPort } from '@thom/folio-domain/core/ports/feedback'
import type { NeedsYouPort } from '@thom/folio-domain/core/ports/needs-you'
import { err, ok, type Result } from '@thom/folio-domain/lib/result'
import { tryCatch } from '@thom/folio-domain/lib/try-catch'
import { Collections } from '@thom/folio-ui/pocketbase-types'
import { getPocketBaseClient } from './client'
import { toEntry, type EntryRecord } from './entries-adapter'
import { COLLECTION as INTERVIEWS, toInterview, type InterviewRecord } from './interviews-adapter'
import { keyed } from './request-key'

type ProjectRow = {
	readonly id: string
	readonly slug: string
	readonly name: string
	readonly expand?: { readonly domain?: { readonly slug: string; readonly expand?: { readonly client?: { readonly slug: string } } } }
}

type IssueRow = {
	readonly id: string
	readonly slug: string
	readonly title: string
	readonly status: string
	readonly archived?: boolean
}

type WithIssue = { readonly project: string; readonly expand?: { readonly issue?: IssueRow } }

const PROJECT_EXPAND = 'domain.client'

const OPEN_HANDOFFS = "kind = 'handoff' && issue.status != 'done' && issue.status != 'cancelled' && issue.archived = false"

const scopeOf = (row: ProjectRow): ProjectScope | undefined => {
	const domain = row.expand?.domain
	const client = domain?.expand?.client

	return domain && client ? { client: client.slug, domain: domain.slug, slug: row.slug, name: row.name } : undefined
}

const ticketOf = (row: IssueRow): FeedTicket => ({
	id: row.id,
	slug: row.slug,
	title: row.title,
	status: row.status as IssueStatus,
	archived: row.archived ?? false,
})

const refOf = (scope: ProjectScope): string => `${scope.client}/${scope.domain}/${scope.slug}`

const failure = (what: string, error: { readonly message: string }) => err(new Error(`Failed to load ${what}: ${error.message}`, { cause: error }))

const createNeedsYouAdapter = (feedback: FeedbackPort): NeedsYouPort => {
	const client = getPocketBaseClient()

	return {
		list: async (): Promise<Result<NeedsYouSources>> => {
			const [projects, interviews, handoffs] = await Promise.all([
				tryCatch(
					client
						.collection(Collections.JournProjects)
						.getFullList<ProjectRow>(keyed('needsYou.projects', { filter: 'archived = false', expand: PROJECT_EXPAND })),
				),
				tryCatch(
					client
						.collection(INTERVIEWS)
						.getFullList<InterviewRecord & WithIssue>(
							keyed('needsYou.interviews', { filter: "finished_at = ''", expand: 'issue' }),
						),
				),
				tryCatch(
					client
						.collection(Collections.JournEntries)
						.getFullList<EntryRecord & WithIssue>(
							keyed('needsYou.handoffs', { filter: OPEN_HANDOFFS, expand: 'issue', sort: '-created' }),
						),
				),
			])
			if (projects.error) return failure('the projects', projects.error)
			if (interviews.error) return failure('the interviews', interviews.error)
			if (handoffs.error) return failure('the handoffs', handoffs.error)

			const scopes = new Map(
				projects.data.flatMap(row => {
					const scope = scopeOf(row)
					return scope ? [[row.id, scope] as const] : []
				}),
			)

			const feedbackLists = await Promise.all(
				[...scopes.values()].map(async scope => ({ scope, result: await feedback.list(refOf(scope)) })),
			)
			const failed = feedbackLists.find(({ result }) => !result.success)
			if (failed && !failed.result.success) return failure(`the feedback of ${failed.scope.name}`, failed.result.error)

			return ok({
				interviews: interviews.data.flatMap(record => {
					const scope = scopes.get(record.project)
					const issue = record.expand?.issue
					const interview = toInterview(record)
					return scope && issue && interview.success
						? [{ project: scope, ticket: ticketOf(issue), interview: interview.value }]
						: []
				}),
				handoffs: handoffs.data.flatMap(record => {
					const scope = scopes.get(record.project)
					const issue = record.expand?.issue
					return scope && issue ? [{ project: scope, ticket: ticketOf(issue), entry: toEntry(record) }] : []
				}),
				feedback: feedbackLists.flatMap(({ scope, result }) =>
					result.success ? result.value.map(item => ({ project: scope, item })) : [],
				),
			})
		},
	}
}

export { createNeedsYouAdapter }
