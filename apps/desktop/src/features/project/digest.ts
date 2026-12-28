import type { ActivityKind } from '@thom/desktop-core/domain/activity'
import { dayKey } from '@thom/desktop-core/domain/age'
import type { Decision } from '@thom/desktop-core/domain/decision'
import { type Entry, entryHeadline } from '@thom/desktop-core/domain/entry'
import type { Plan } from '@thom/desktop-core/domain/plan'
import type { Ticket } from '@thom/desktop-core/domain/ticket'
import { decisionPath, docPath, journalEntryPath, logPath, planPath, ticketPath } from '_/app/route-paths'

type DigestTarget = {
	readonly label: string
	readonly href: string
}

type DigestItem = {
	readonly id: string
	readonly kind: ActivityKind
	readonly at: Date
	readonly headline: string
	readonly detail?: string
	readonly body?: string
	readonly reference?: string
	readonly target?: DigestTarget
	readonly href?: string
	readonly ticketId?: string
	readonly planId?: string
}

type DigestDay = {
	readonly day: string
	readonly date: Date
	readonly items: readonly DigestItem[]
}

const entryHref = (project: string, entry: Entry): string | undefined => {
	if (entry.kind === 'doc') return docPath(project, entry.slug ?? entry.id)
	if (entry.kind === 'journal') return journalEntryPath(project, entry.slug ?? entry.id)
	if (entry.kind === 'log' || entry.kind === 'handoff' || entry.kind === 'resolution') {
		return logPath(project, entry.id)
	}
	return undefined
}

const entryBody = (entry: Entry): string => {
	const body = entry.body.trim()
	if (entry.title.trim() !== '') return body === entry.title.trim() ? '' : body
	return body.split('\n').slice(1).join('\n').trim()
}

const entryReference = (entry: Entry): string =>
	[entry.branch, entry.pr === '' ? '' : `#${entry.pr.replace(/^#/, '')}`].filter(part => part !== '').join(' · ')

const digestItems = (
	project: string,
	entries: readonly Entry[],
	decisions: readonly Decision[],
	tickets: readonly Ticket[],
	plans: readonly Plan[],
): readonly DigestItem[] => {
	const ticketById = new Map(tickets.map(ticket => [ticket.id, ticket]))
	const planById = new Map(plans.map(plan => [plan.id, plan]))

	const items: DigestItem[] = entries.map(entry => {
		const ticket = entry.ticketId === undefined ? undefined : ticketById.get(entry.ticketId)
		const plan = entry.planId === undefined ? undefined : planById.get(entry.planId)
		return {
			id: `entry:${entry.id}`,
			kind: entry.kind,
			at: entry.createdAt,
			headline: entryHeadline(entry),
			body: entryBody(entry),
			reference: entryReference(entry),
			...(ticket
				? { target: { label: ticket.title, href: ticketPath(project, ticket.slug) } }
				: plan
					? { target: { label: plan.title, href: planPath(project, plan.slug) } }
					: {}),
			...(entryHref(project, entry) === undefined ? {} : { href: entryHref(project, entry) }),
			...(entry.ticketId === undefined ? {} : { ticketId: entry.ticketId }),
			...(entry.planId === undefined ? {} : { planId: entry.planId }),
		}
	})

	for (const decision of decisions) {
		items.push({
			id: `decision:${decision.id}`,
			kind: 'decision',
			at: decision.decidedAt ?? decision.createdAt,
			headline: `${decision.reference} · ${decision.title}`,
			detail: decision.chosen === '' ? decision.status : `${decision.status} · chose ${decision.chosen}`,
			href: decisionPath(project, decision.number),
			...(decision.ticketId === undefined ? {} : { ticketId: decision.ticketId }),
		})
	}

	return items.sort((left, right) => right.at.getTime() - left.at.getTime())
}

const digestDays = (items: readonly DigestItem[]): readonly DigestDay[] =>
	items.reduce<DigestDay[]>((days, item) => {
		const day = dayKey(item.at)
		const last = days.at(-1)
		if (last?.day === day) return [...days.slice(0, -1), { ...last, items: [...last.items, item] }]
		return [...days, { day, date: item.at, items: [item] }]
	}, [])

export { digestDays, digestItems }
export type { DigestDay, DigestItem, DigestTarget }
