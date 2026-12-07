import type { Entry, EntryKind } from '@thom/desktop-core/domain/entry'
import type { Project } from '@thom/desktop-core/domain/project'
import type { Priority, Size, Ticket, TicketStatus, Wayfinder } from '@thom/desktop-core/domain/ticket'
import type { WorkspaceInfo } from '@thom/desktop-core/domain/workspace'

type WorkspaceDto = WorkspaceInfo

type ProjectDto = {
	readonly id: string
	readonly slug: string
	readonly name: string
	readonly description: string
	readonly client: string
	readonly domain: string
	readonly archived: boolean
}

type TicketDto = {
	readonly id: string
	readonly slug: string
	readonly project_id: string
	readonly title: string
	readonly body: string
	readonly status: TicketStatus
	readonly priority: Priority
	readonly size: Size | null
	readonly note: string
	readonly resolution: string
	readonly parent_id: string | null
	readonly plan_id: string | null
	readonly depends_on: readonly string[]
	readonly related_to: readonly string[]
	readonly tags: readonly string[]
	readonly assignee: string
	readonly due_date: string | null
	readonly wayfinder: Wayfinder | null
	readonly archived: boolean
	readonly created_at: string
	readonly updated_at: string
}

type EntryDto = {
	readonly id: string
	readonly project_id: string
	readonly ticket_id: string | null
	readonly plan_id: string | null
	readonly kind: EntryKind
	readonly slug: string | null
	readonly title: string
	readonly body: string
	readonly branch: string
	readonly pr: string
	readonly created_by: string
	readonly tags: readonly string[]
	readonly created_at: string
	readonly updated_at: string
}

const toProject = (dto: ProjectDto): Project => ({ ...dto })

const toTicket = (dto: TicketDto): Ticket => ({
	id: dto.id,
	slug: dto.slug,
	projectId: dto.project_id,
	title: dto.title,
	body: dto.body,
	status: dto.status,
	priority: dto.priority,
	...(dto.size === null ? {} : { size: dto.size }),
	...(dto.parent_id === null ? {} : { parentId: dto.parent_id }),
	...(dto.plan_id === null ? {} : { planId: dto.plan_id }),
	dependsOn: dto.depends_on,
	relatedTo: dto.related_to,
	tags: dto.tags,
	note: dto.note,
	resolution: dto.resolution,
	assignee: dto.assignee,
	...(dto.due_date === null ? {} : { dueDate: new Date(dto.due_date) }),
	...(dto.wayfinder === null ? {} : { wayfinder: dto.wayfinder }),
	archived: dto.archived,
	createdAt: new Date(dto.created_at),
	updatedAt: new Date(dto.updated_at),
})

const toEntry = (dto: EntryDto): Entry => ({
	id: dto.id,
	projectId: dto.project_id,
	...(dto.ticket_id === null ? {} : { ticketId: dto.ticket_id }),
	...(dto.plan_id === null ? {} : { planId: dto.plan_id }),
	kind: dto.kind,
	...(dto.slug === null ? {} : { slug: dto.slug }),
	title: dto.title,
	body: dto.body,
	branch: dto.branch,
	pr: dto.pr,
	createdBy: dto.created_by,
	tags: dto.tags,
	createdAt: new Date(dto.created_at),
	updatedAt: new Date(dto.updated_at),
})

export { toEntry, toProject, toTicket }
export type { EntryDto, ProjectDto, TicketDto, WorkspaceDto }
