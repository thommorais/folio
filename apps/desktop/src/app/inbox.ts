import type { InboxItem } from '@thom/desktop-core/domain/activity'
import { entryHeadline } from '@thom/desktop-core/domain/entry'
import { isTerminal } from '@thom/desktop-core/domain/ticket'
import type { Flag } from '@thom/desktop-core/domain/flag'
import type { FlagsPort } from '@thom/desktop-core/ports/flags'
import type { InboxPort } from '@thom/desktop-core/ports/inbox'
import type { EntriesPort } from '@thom/desktop-core/ports/entries'
import { openQuestions } from '@thom/desktop-core/domain/interview'
import type { FeedbackPort } from '@thom/desktop-core/ports/feedback'
import type { InterviewsPort } from '@thom/desktop-core/ports/interviews'
import type { ProjectsPort } from '@thom/desktop-core/ports/projects'
import type { TicketsPort } from '@thom/desktop-core/ports/tickets'
import { err, ok, type Safe } from '@thom/safe-return'
import { decisionPath, docPath, interviewPath, projectPath, sessionPath, ticketPath } from './route-paths'

type InboxSources = {
	readonly projects: ProjectsPort
	readonly tickets: TicketsPort
	readonly entries: EntriesPort
	readonly feedback: FeedbackPort
	readonly interviews: InterviewsPort
	readonly flags?: FlagsPort
}

const flagPath = (project: string, flag: Flag): string => {
	if (flag.record === 'ticket') return ticketPath(project, flag.slug)
	if (flag.record === 'doc') return docPath(project, flag.slug)
	if (flag.record === 'session') return sessionPath(project, flag.slug)
	return decisionPath(project, flag.slug)
}

const createDerivedInbox = (sources: InboxSources): InboxPort => ({
	list: async (): Promise<Safe<readonly InboxItem[], 'unavailable'>> => {
		const projects = await sources.projects.list()
		if (!projects.success) return err('unavailable')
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
					unread: true,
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
					unread: true,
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
					unread: true,
				})
			}

			const flags = await sources.flags?.list(project.slug)
			for (const flag of flags?.success ? flags.data : []) {
				items.push({
					id: `flag:${flag.kind}:${flag.id}:${flag.at.getTime()}`,
					kind: 'flag',
					title: flag.title,
					preview: flag.reason,
					projectName: project.name,
					projectSlug: project.slug,
					href: flagPath(project.slug, flag),
					at: flag.at,
					unread: true,
				})
			}
		}

		return ok(items.sort((left, right) => right.at.getTime() - left.at.getTime()))
	},
})

export { createDerivedInbox }
