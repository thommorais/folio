import type { InboxItem } from '@thom/desktop-core/domain/activity'
import { entryHeadline } from '@thom/desktop-core/domain/entry'
import { isTerminal } from '@thom/desktop-core/domain/ticket'
import type { InboxPort } from '@thom/desktop-core/ports/inbox'
import type { EntriesPort } from '@thom/desktop-core/ports/entries'
import { openQuestions } from '@thom/desktop-core/domain/interview'
import type { FeedbackPort } from '@thom/desktop-core/ports/feedback'
import type { InterviewsPort } from '@thom/desktop-core/ports/interviews'
import type { ProjectsPort } from '@thom/desktop-core/ports/projects'
import type { TicketsPort } from '@thom/desktop-core/ports/tickets'
import { err, ok, type Safe } from '@thom/safe-return'
import { interviewPath, projectPath, ticketPath } from './route-paths'

const READ_KEY = 'folio.inbox.read'

const readIds = (): ReadonlySet<string> => {
	try {
		const stored = JSON.parse(window.localStorage.getItem(READ_KEY) ?? '[]') as unknown
		return new Set(Array.isArray(stored) ? stored.filter((id): id is string => typeof id === 'string') : [])
	} catch {
		return new Set()
	}
}

const markRead = (ids: readonly string[]): void => {
	const next = new Set([...readIds(), ...ids])
	window.localStorage.setItem(READ_KEY, JSON.stringify([...next]))
}

const markAllRead = (items: readonly InboxItem[]): void => markRead(items.map(item => item.id))

type InboxSources = {
	readonly projects: ProjectsPort
	readonly tickets: TicketsPort
	readonly entries: EntriesPort
	readonly feedback: FeedbackPort
	readonly interviews: InterviewsPort
}

const createDerivedInbox = (sources: InboxSources): InboxPort => ({
	list: async (): Promise<Safe<readonly InboxItem[], 'unavailable'>> => {
		const projects = await sources.projects.list()
		if (!projects.success) return err('unavailable')
		const read = readIds()
		const items: InboxItem[] = []
		const active = projects.data.filter(project => !project.archived)

		for (const project of active) {
			const [tickets, entries, feedback, interviews] = await Promise.all([
				sources.tickets.list(project.slug, { includeArchived: false }),
				sources.entries.list(project.slug, {}),
				sources.feedback.list(project.slug, { status: 'open' }),
				sources.interviews.list(project.slug),
			])
			if (!tickets.success || !entries.success || !feedback.success || !interviews.success) {
				return err('unavailable')
			}

			for (const entry of entries.data) {
				if (entry.kind !== 'handoff' || entry.ticketId === undefined) continue
				const ticket = tickets.data.find(item => item.id === entry.ticketId)
				if (!ticket || isTerminal(ticket.status)) continue
				items.push({
					id: `entry:${entry.id}`,
					kind: 'handoff',
					title: ticket.title,
					preview: entryHeadline(entry),
					projectName: project.name,
					projectSlug: project.slug,
					href: ticketPath(project.slug, ticket.slug),
					at: entry.createdAt,
					unread: !read.has(`entry:${entry.id}`),
				})
			}

			for (const interview of interviews.data) {
				const open = openQuestions(interview)
				if (interview.status !== 'active' || open.length === 0) continue
				items.push({
					id: `interview:${interview.id}`,
					kind: 'interview',
					title: interview.topic,
					preview: `${open.length} open ${open.length === 1 ? 'question' : 'questions'}`,
					projectName: project.name,
					projectSlug: project.slug,
					href: interviewPath(project.slug, interview.slug),
					at: interview.updatedAt,
					unread: !read.has(`interview:${interview.id}`),
				})
			}

			for (const item of feedback.data) {
				items.push({
					id: `feedback:${item.id}`,
					kind: 'feedback',
					title: item.page,
					preview: item.content,
					projectName: project.name,
					projectSlug: project.slug,
					href: projectPath(project.slug, 'feedback'),
					at: item.updatedAt,
					unread: !read.has(`feedback:${item.id}`),
				})
			}
		}

		return ok(items.sort((left, right) => right.at.getTime() - left.at.getTime()))
	},
})

export { createDerivedInbox, markAllRead, markRead, readIds }
