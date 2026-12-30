import type { Decision, DecisionOption, DecisionStatus } from '@thom/desktop-core/domain/decision'
import type { Entry, EntryKind, HandoffOutcome } from '@thom/desktop-core/domain/entry'
import type { TicketEvent, TicketEventKind } from '@thom/desktop-core/domain/event'
import type {
	Feedback,
	FeedbackCorrection,
	FeedbackKind,
	FeedbackMessage,
	FeedbackStatus,
} from '@thom/desktop-core/domain/feedback'
import type { Interview, InterviewQuestion, InterviewStatus, QuestionStatus } from '@thom/desktop-core/domain/interview'
import type { Knowledge } from '@thom/desktop-core/domain/knowledge'
import type { Plan, PlanStatus } from '@thom/desktop-core/domain/plan'
import type { Project } from '@thom/desktop-core/domain/project'
import type { SearchHit, SearchKind } from '@thom/desktop-core/domain/search'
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
	readonly started_at: string | null
	readonly closed_at: string | null
	readonly updated_by: string
	readonly archived_at: string | null
	readonly archived_by: string
	readonly verify?: {
		readonly run_id: string
		readonly passed: number
		readonly failed: number
		readonly at: string
	} | null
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
	readonly external_ref: string
	readonly outcome: string | null
	readonly verify?: { readonly run_id: string; readonly passed: number; readonly failed: number } | null
	readonly created_by: string
	readonly tags: readonly string[]
	readonly created_at: string
	readonly updated_at: string
	readonly updated_by: string
	readonly archived: boolean
	readonly archived_at: string | null
	readonly archived_by: string
}

type AuditDto = {
	readonly updated_by: string
	readonly archived_at: string | null
	readonly archived_by: string
}

const toAudit = (dto: AuditDto) => ({
	...(dto.updated_by === '' ? {} : { updatedBy: dto.updated_by }),
	...(dto.archived_at === null ? {} : { archivedAt: new Date(dto.archived_at) }),
	...(dto.archived_by === '' ? {} : { archivedBy: dto.archived_by }),
})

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
	...(dto.started_at === null ? {} : { startedAt: new Date(dto.started_at) }),
	...(dto.closed_at === null ? {} : { closedAt: new Date(dto.closed_at) }),
	...(dto.verify
		? {
				verify: {
					runId: dto.verify.run_id,
					passed: dto.verify.passed,
					failed: dto.verify.failed,
					at: new Date(dto.verify.at),
				},
			}
		: {}),
	...toAudit(dto),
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
	...(dto.external_ref === '' ? {} : { externalRef: dto.external_ref }),
	...(dto.outcome === null ? {} : { outcome: dto.outcome as HandoffOutcome }),
	...(dto.verify ? { verify: { runId: dto.verify.run_id, passed: dto.verify.passed, failed: dto.verify.failed } } : {}),
	createdBy: dto.created_by,
	tags: dto.tags,
	createdAt: new Date(dto.created_at),
	updatedAt: new Date(dto.updated_at),
	...(dto.archived ? { archived: true } : {}),
	...toAudit(dto),
})

type PlanDto = {
	readonly id: string
	readonly project_id: string
	readonly ticket_id: string | null
	readonly slug: string
	readonly title: string
	readonly goal: string
	readonly status: PlanStatus
	readonly tags: readonly string[]
	readonly created_by: string
	readonly created_at: string
	readonly updated_at: string
}

type DecisionOptionDto = {
	readonly key: string
	readonly text: string
	readonly pros: readonly string[]
	readonly cons: readonly string[]
}

type DecisionDto = {
	readonly id: string
	readonly project_id: string
	readonly number: number
	readonly reference: string
	readonly slug: string
	readonly title: string
	readonly context: string
	readonly drivers: readonly string[]
	readonly options: readonly DecisionOptionDto[]
	readonly chosen: string
	readonly outcome: string
	readonly why: string
	readonly positive: readonly string[]
	readonly negative: readonly string[]
	readonly links: readonly string[]
	readonly status: DecisionStatus
	readonly version: number
	readonly ticket_id: string | null
	readonly interview_id: string | null
	readonly question_id: string
	readonly supersedes: string | null
	readonly superseded_by: string | null
	readonly decided_at: string | null
	readonly created_by: string
	readonly created_at: string
	readonly updated_at: string
}

type KnowledgeDto = {
	readonly id: string
	readonly slug: string
	readonly title: string
	readonly body: string
	readonly symptom: string
	readonly errors: readonly string[]
	readonly cause: string
	readonly fix: string
	readonly verification: string
	readonly source: string
	readonly created_by: string
	readonly tags: readonly string[]
	readonly created_at: string
	readonly updated_at: string
}

type FeedbackMessageDto = {
	readonly id: string
	readonly author: string
	readonly content: string
	readonly created_at: string
}

type FeedbackCorrectionDto = {
	readonly id: string
	readonly author: string
	readonly content: string
	readonly resolved: boolean
	readonly created_at: string
}

type FeedbackDto = {
	readonly id: string
	readonly project_id: string
	readonly ticket_id: string | null
	readonly kind: FeedbackKind
	readonly page: string
	readonly host: string
	readonly author: string
	readonly content: string
	readonly status: FeedbackStatus
	readonly messages: readonly FeedbackMessageDto[]
	readonly corrections: readonly FeedbackCorrectionDto[]
	readonly created_at: string
	readonly updated_at: string
}

type SearchHitDto = {
	readonly kind: SearchKind
	readonly id: string
	readonly project_slug: string | null
	readonly slug: string | null
	readonly title: string
	readonly snippet: string
	readonly archived: boolean
}

type TicketEventDto = {
	readonly id: string
	readonly project_id: string
	readonly ticket_id: string
	readonly kind: TicketEventKind
	readonly from: string
	readonly to: string
	readonly actor: string
	readonly source: string
	readonly agent: string
	readonly at: string
	readonly meta: Record<string, string>
}

const toPlan = (dto: PlanDto): Plan => ({
	id: dto.id,
	projectId: dto.project_id,
	...(dto.ticket_id === null ? {} : { ticketId: dto.ticket_id }),
	slug: dto.slug,
	title: dto.title,
	goal: dto.goal,
	status: dto.status,
	tags: dto.tags,
	createdBy: dto.created_by,
	createdAt: new Date(dto.created_at),
	updatedAt: new Date(dto.updated_at),
})

const toDecisionOption = (dto: DecisionOptionDto): DecisionOption => ({
	key: dto.key,
	text: dto.text,
	pros: dto.pros,
	cons: dto.cons,
})

const toDecision = (dto: DecisionDto): Decision => ({
	id: dto.id,
	projectId: dto.project_id,
	number: dto.number,
	reference: dto.reference,
	slug: dto.slug,
	title: dto.title,
	context: dto.context,
	drivers: dto.drivers,
	options: dto.options.map(toDecisionOption),
	chosen: dto.chosen,
	outcome: dto.outcome,
	why: dto.why,
	positive: dto.positive,
	negative: dto.negative,
	links: dto.links,
	status: dto.status,
	version: dto.version,
	...(dto.ticket_id === null ? {} : { ticketId: dto.ticket_id }),
	...(dto.interview_id === null ? {} : { interviewId: dto.interview_id }),
	questionId: dto.question_id,
	...(dto.supersedes === null ? {} : { supersedes: dto.supersedes }),
	...(dto.superseded_by === null ? {} : { supersededBy: dto.superseded_by }),
	...(dto.decided_at === null ? {} : { decidedAt: new Date(dto.decided_at) }),
	createdBy: dto.created_by,
	createdAt: new Date(dto.created_at),
	updatedAt: new Date(dto.updated_at),
})

const toKnowledge = (dto: KnowledgeDto): Knowledge => ({
	id: dto.id,
	slug: dto.slug,
	title: dto.title,
	body: dto.body,
	symptom: dto.symptom,
	errors: dto.errors,
	cause: dto.cause,
	fix: dto.fix,
	verification: dto.verification,
	source: dto.source,
	createdBy: dto.created_by,
	tags: dto.tags,
	createdAt: new Date(dto.created_at),
	updatedAt: new Date(dto.updated_at),
})

const toFeedbackMessage = (dto: FeedbackMessageDto): FeedbackMessage => ({
	id: dto.id,
	author: dto.author,
	content: dto.content,
	createdAt: new Date(dto.created_at),
})

const toFeedbackCorrection = (dto: FeedbackCorrectionDto): FeedbackCorrection => ({
	id: dto.id,
	author: dto.author,
	content: dto.content,
	resolved: dto.resolved,
	createdAt: new Date(dto.created_at),
})

const toFeedback = (dto: FeedbackDto): Feedback => ({
	id: dto.id,
	projectId: dto.project_id,
	...(dto.ticket_id === null ? {} : { ticketId: dto.ticket_id }),
	kind: dto.kind,
	page: dto.page,
	host: dto.host,
	author: dto.author,
	content: dto.content,
	status: dto.status,
	messages: dto.messages.map(toFeedbackMessage),
	corrections: dto.corrections.map(toFeedbackCorrection),
	createdAt: new Date(dto.created_at),
	updatedAt: new Date(dto.updated_at),
})

const toSearchHit = (dto: SearchHitDto): SearchHit => ({
	kind: dto.kind,
	id: dto.id,
	...(dto.project_slug === null ? {} : { projectSlug: dto.project_slug }),
	...(dto.slug === null ? {} : { slug: dto.slug }),
	title: dto.title,
	snippet: dto.snippet,
	...(dto.archived ? { archived: true } : {}),
})

const toTicketEvent = (dto: TicketEventDto): TicketEvent => ({
	id: dto.id,
	projectId: dto.project_id,
	ticketId: dto.ticket_id,
	kind: dto.kind,
	from: dto.from,
	to: dto.to,
	actor: dto.actor,
	source: dto.source,
	agent: dto.agent,
	at: new Date(dto.at),
	meta: dto.meta,
})

export { toDecision, toEntry, toFeedback, toKnowledge, toPlan, toProject, toSearchHit, toTicket, toTicketEvent }
export type {
	DecisionDto,
	DecisionOptionDto,
	EntryDto,
	FeedbackCorrectionDto,
	FeedbackDto,
	FeedbackMessageDto,
	KnowledgeDto,
	PlanDto,
	ProjectDto,
	SearchHitDto,
	TicketDto,
	TicketEventDto,
	WorkspaceDto,
}

type InterviewTermDto = {
	readonly term: string
	readonly definition: string
	readonly avoid: readonly string[]
}

type InterviewOptionDto = {
	readonly key: string
	readonly text: string
}

type InterviewRecommendationDto = {
	readonly option: string
	readonly why: string
}

type InterviewAnswerDto = {
	readonly kind: string
	readonly option: string | null
	readonly text: string | null
}

type InterviewMessageDto = {
	readonly role: string
	readonly body: string
	readonly at: string
}

type InterviewQuestionDto = {
	readonly id: string
	readonly round: number
	readonly deps: readonly string[]
	readonly title: string
	readonly body: string
	readonly options: readonly InterviewOptionDto[]
	readonly recommendation: InterviewRecommendationDto | null
	readonly status: QuestionStatus
	readonly durable: boolean
	readonly answer: InterviewAnswerDto | null
	readonly thread: readonly InterviewMessageDto[]
}

type InterviewDto = {
	readonly id: string
	readonly project_id: string
	readonly slug: string
	readonly topic: string
	readonly status: InterviewStatus
	readonly ticket_id: string | null
	readonly terms: readonly InterviewTermDto[]
	readonly questions: readonly InterviewQuestionDto[]
	readonly created_by: string
	readonly finished_at: string | null
	readonly created_at: string
	readonly updated_at: string
}

const toInterviewQuestion = (dto: InterviewQuestionDto): InterviewQuestion => ({
	id: dto.id,
	round: dto.round,
	deps: dto.deps,
	title: dto.title,
	body: dto.body,
	options: dto.options.map(option => ({ key: option.key, text: option.text })),
	...(dto.recommendation === null ? {} : { recommendation: { ...dto.recommendation } }),
	status: dto.status,
	durable: dto.durable,
	...(dto.answer === null
		? {}
		: {
				answer: {
					kind: dto.answer.kind,
					...(dto.answer.option === null ? {} : { option: dto.answer.option }),
					...(dto.answer.text === null ? {} : { text: dto.answer.text }),
				},
			}),
	thread: dto.thread.map(message => ({ role: message.role, body: message.body, at: new Date(message.at) })),
})

const toInterview = (dto: InterviewDto): Interview => ({
	id: dto.id,
	projectId: dto.project_id,
	slug: dto.slug,
	topic: dto.topic,
	status: dto.status,
	...(dto.ticket_id === null ? {} : { ticketId: dto.ticket_id }),
	terms: dto.terms.map(term => ({ term: term.term, definition: term.definition, avoid: term.avoid })),
	questions: dto.questions.map(toInterviewQuestion),
	createdBy: dto.created_by,
	...(dto.finished_at === null ? {} : { finishedAt: new Date(dto.finished_at) }),
	createdAt: new Date(dto.created_at),
	updatedAt: new Date(dto.updated_at),
})

export { toInterview }
export type { InterviewDto, InterviewQuestionDto }
