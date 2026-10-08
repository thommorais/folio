import type { Sort, IssueSortField } from './sort'
import type { Result } from '_/lib/result'
import type { Issue, IssueKind, IssueStatus, Priority, Size } from '../domain/issue'
import type { Signal } from './live'
import type { Unsubscribe } from './subscription'

export type IssueFilter = {
	readonly sort?: Sort<IssueSortField>
	readonly kind?: IssueKind
	readonly parentId?: string
	readonly planId?: string
	readonly status?: readonly IssueStatus[]
	readonly priority?: Priority
	readonly tags?: readonly string[]
	readonly search?: string
	readonly archived?: boolean
	readonly limit?: number
	readonly offset?: number
}

export type IssueQuery = {
	readonly project: string
	readonly filter: IssueFilter
}

export type IssueSignals = {
	readonly issues: Signal<IssueQuery>
	readonly links: Signal<void>
}

export type CreateIssueInput = {
	readonly kind: IssueKind
	readonly title: string
	readonly body?: string
	readonly priority?: Priority
	readonly size?: Size
}

export type UpdateIssueInput = {
	readonly title: string
	readonly body: string
	readonly priority: Priority
	readonly size: Size | null
}

export type ResolveIssueInput = {
	readonly answer: string
	readonly detail: string
	readonly status: 'done' | 'cancelled'
}

export type IssuesPort = {
	readonly count: (project: string, filter?: IssueFilter) => Promise<Result<number>>
	readonly list: (project: string, filter?: IssueFilter) => Promise<Result<ReadonlyArray<Issue>>>
	readonly get: (project: string, slug: string) => Promise<Result<Issue>>
	readonly getById: (project: string, id: string) => Promise<Result<Issue>>
	readonly create: (project: string, input: CreateIssueInput) => Promise<Result<{ readonly slug: string }>>
	readonly update: (id: string, input: UpdateIssueInput) => Promise<Result<void>>
	readonly setStatus: (id: string, status: IssueStatus) => Promise<Result<void>>
	readonly resolve: (projectId: string, id: string, input: ResolveIssueInput) => Promise<Result<void>>
	readonly setArchived: (id: string, archived: boolean) => Promise<Result<void>>
	readonly remove: (id: string) => Promise<Result<void>>
	readonly subscribeToRecord: (
		project: string,
		id: string,
		onChange: (record: Issue) => void,
		onGone: () => void,
	) => Promise<Result<Unsubscribe>>
}
