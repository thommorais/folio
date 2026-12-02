import type { Entry } from './entry'
import { FEEDBACK_STATUS, feedbackUrl, type FeedbackItem } from './feedback'
import { firstOpenQuestion, openCount, type Interview } from './interview'
import { isTerminal, type IssueStatus } from './issue'
import { repoName, runTitle, runWhere, type VerifyRun } from './verify-run'

type ProjectScope = {
	readonly client: string
	readonly domain: string
	readonly slug: string
	readonly name: string
}

type FeedTicket = {
	readonly id: string
	readonly slug: string
	readonly title: string
	readonly status: IssueStatus
	readonly archived: boolean
}

type NeedsYouSources = {
	readonly interviews: readonly {
		readonly project: ProjectScope
		readonly ticket: FeedTicket
		readonly interview: Interview
	}[]
	readonly handoffs: readonly {
		readonly project: ProjectScope
		readonly ticket: FeedTicket
		readonly entry: Entry
	}[]
	readonly feedback: readonly {
		readonly project: ProjectScope
		readonly item: FeedbackItem
	}[]
}

type Common = {
	readonly key: string
	readonly title: string
	readonly preview: string
	readonly at: Date
}

type InProject = Common & { readonly project: ProjectScope }

type NeedsYouItem =
	| (InProject & { readonly kind: 'interview'; readonly ticket: string; readonly count: number })
	| (InProject & { readonly kind: 'handoff'; readonly ticket: string; readonly failed: boolean })
	| (InProject & { readonly kind: 'feedback'; readonly url: string })
	| (Common & { readonly kind: 'run'; readonly run: string; readonly where: string })
	| (Common & { readonly kind: 'review'; readonly review: string; readonly where: string; readonly command: string })

type ReviewRequest = {
	readonly id: string
	readonly repo: string
	readonly dir: string
	readonly goal: string
	readonly status: string
	readonly at: Date
}

const firstLine = (text: string): string => text.split('\n', 1)[0]?.trim() ?? ''

const interviewItems = (sources: NeedsYouSources['interviews']): NeedsYouItem[] =>
	sources.flatMap(({ project, ticket, interview }) => {
		const count = openCount(interview.questions)
		if (interview.finishedAt !== undefined || count === 0) return []

		return [
			{
				kind: 'interview' as const,
				key: `interview:${interview.id}`,
				project,
				ticket: ticket.slug,
				title: ticket.title,
				preview: firstOpenQuestion(interview.questions)?.title ?? '',
				count,
				at: interview.agentSince,
			},
		]
	})

const handoffItems = (sources: NeedsYouSources['handoffs']): NeedsYouItem[] => {
	const newest = new Map<string, NeedsYouSources['handoffs'][number]>()
	for (const source of sources) {
		if (isTerminal(source.ticket.status) || source.ticket.archived) continue
		const kept = newest.get(source.ticket.id)
		if (kept === undefined || source.entry.createdAt > kept.entry.createdAt) newest.set(source.ticket.id, source)
	}

	return [...newest.values()].map(({ project, ticket, entry }) => ({
		kind: 'handoff' as const,
		key: `handoff:${entry.id}`,
		project,
		ticket: ticket.slug,
		title: ticket.title,
		preview: firstLine(entry.body),
		failed: entry.outcome === 'failed',
		at: entry.createdAt,
	}))
}

const lastActivity = (item: FeedbackItem): Date =>
	item.messages.reduce((latest, message) => (message.at > latest ? message.at : latest), item.createdAt)

const feedbackItems = (sources: NeedsYouSources['feedback']): NeedsYouItem[] =>
	sources
		.filter(({ item }) => item.status === FEEDBACK_STATUS.OPEN)
		.map(({ project, item }) => ({
			kind: 'feedback' as const,
			key: `feedback:${item.kind}:${item.id}`,
			project,
			title: item.summary,
			preview: `${item.host}${item.page}`,
			url: feedbackUrl(item.host, item.page),
			at: lastActivity(item),
		}))

const checkName = (check: VerifyRun['checks'][number]): string =>
	check.package ? `${check.package}:${check.name}` : check.name

const runItems = (runs: readonly VerifyRun[]): NeedsYouItem[] => {
	const newest = new Map<string, VerifyRun>()
	for (const run of runs) {
		if (!run.finished || run.lost) continue
		const place = `${run.repo}\n${run.path}`
		const kept = newest.get(place)
		if (kept === undefined || run.startedAt > kept.startedAt) newest.set(place, run)
	}

	return [...newest.values()]
		.filter(run => run.failed)
		.map(run => ({
			kind: 'run' as const,
			key: `run:${run.id}`,
			run: run.id,
			where: runWhere(run),
			title: runTitle(run),
			preview: run.checks
				.filter(check => check.state === 'fail')
				.map(checkName)
				.join(' · '),
			at: run.finishedAt ?? run.startedAt,
		}))
}

const REVIEW_PREVIEW: Record<string, string> = {
	awaiting_human: 'Both agents signed off',
	needs_human: 'The review ran out of budget with gaps left',
}

const shellQuote = (text: string): string => `'${text.replaceAll("'", "'\\''")}'`

const reviewItems = (reviews: readonly ReviewRequest[]): NeedsYouItem[] =>
	reviews.map(review => ({
		kind: 'review' as const,
		key: `review:${review.id}`,
		review: review.id,
		where: repoName(review.repo),
		title: review.goal || `Review ${review.id}`,
		preview: REVIEW_PREVIEW[review.status] ?? review.status,
		command: `cd ${shellQuote(review.dir)} && folio-review decide ${review.id} --outcome accept`,
		at: review.at,
	}))

const needsYou = (
	sources: NeedsYouSources,
	runs: readonly VerifyRun[] = [],
	reviews: readonly ReviewRequest[] = [],
): readonly NeedsYouItem[] =>
	[
		...interviewItems(sources.interviews),
		...handoffItems(sources.handoffs),
		...feedbackItems(sources.feedback),
		...runItems(runs),
		...reviewItems(reviews),
	].sort((a, b) => b.at.getTime() - a.at.getTime())

type ReadMarks = Readonly<Record<string, string>>

const isUnread = (item: NeedsYouItem, marks: ReadMarks): boolean => {
	const mark = marks[item.key]
	return mark === undefined || item.at.getTime() > Date.parse(mark)
}

const unreadCount = (items: readonly NeedsYouItem[], marks: ReadMarks): number =>
	items.filter(item => isUnread(item, marks)).length

const markRead = (marks: ReadMarks, item: NeedsYouItem, items: readonly NeedsYouItem[]): ReadMarks => {
	const kept = items.flatMap(feed => {
		const mark = marks[feed.key]
		return mark === undefined ? [] : [[feed.key, mark] as const]
	})
	return { ...Object.fromEntries(kept), [item.key]: item.at.toISOString() }
}

export { isUnread, markRead, needsYou, unreadCount }
export type { FeedTicket, NeedsYouItem, NeedsYouSources, ProjectScope, ReadMarks, ReviewRequest }
