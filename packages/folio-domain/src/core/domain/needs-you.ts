import type { Entry } from './entry'
import { FEEDBACK_STATUS, feedbackUrl, type FeedbackItem } from './feedback'
import { firstOpenQuestion, openCount, type Interview } from './interview'
import { isTerminal, type IssueStatus } from './issue'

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
	readonly project: ProjectScope
	readonly title: string
	readonly preview: string
	readonly at: Date
}

type NeedsYouItem =
	| (Common & { readonly kind: 'interview'; readonly ticket: string; readonly count: number })
	| (Common & { readonly kind: 'handoff'; readonly ticket: string })
	| (Common & { readonly kind: 'feedback'; readonly url: string })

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

const needsYou = (sources: NeedsYouSources): readonly NeedsYouItem[] =>
	[...interviewItems(sources.interviews), ...handoffItems(sources.handoffs), ...feedbackItems(sources.feedback)].sort(
		(a, b) => b.at.getTime() - a.at.getTime(),
	)

export { needsYou }
export type { FeedTicket, NeedsYouItem, NeedsYouSources, ProjectScope }
