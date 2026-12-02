import type { Entry, EntryId } from '@thom/folio-domain/core/domain/entry'
import type { Issue, IssueId } from '@thom/folio-domain/core/domain/issue'
import type { Plan, PlanId } from '@thom/folio-domain/core/domain/plan'
import type { ProjectId } from '@thom/folio-domain/core/domain/project'

const at = new Date('2026-01-01')

const anIssue = (id: string, over: Partial<Issue> = {}): Issue => ({
	id: id as IssueId,
	kind: 'ticket',
	projectId: 'p1' as ProjectId,
	planId: undefined,
	slug: id,
	title: id,
	body: '',
	status: 'open',
	priority: 'medium',
	size: undefined,
	assignee: undefined,
	tags: [],
	position: 0,
	dueDate: undefined,
	wayfinder: undefined,
	externalRef: '',
	note: '',
	noteAt: undefined,
	resolution: '',
	resolutionEntry: undefined,
	createdBy: undefined,
	createdAt: at,
	updatedAt: at,
	parentId: undefined,
	childCount: 0,
	dependsOn: [],
	relatedTo: [],
	blocked: false,
	archived: false,
	...over,
})

const aPlan = (id: string, over: Partial<Plan> = {}): Plan => ({
	id: id as PlanId,
	projectId: 'p1' as ProjectId,
	ticketId: undefined,
	title: id,
	goal: '',
	status: 'draft',
	tags: [],
	createdBy: undefined,
	createdAt: at,
	updatedAt: at,
	...over,
})

const anEntry = (id: string, over: Partial<Entry> = {}): Entry => ({
	id: id as EntryId,
	kind: 'journal',
	projectId: 'p1' as ProjectId,
	issueId: undefined,
	planId: undefined,
	slug: '',
	title: '',
	body: '',
	branch: '',
	pr: '',
	externalRef: '',
	tags: [],
	outcome: undefined,
	createdBy: undefined,
	createdAt: at,
	updatedAt: at,
	...over,
})

export { anEntry, anIssue, aPlan }
