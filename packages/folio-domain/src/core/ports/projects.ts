import type { Result } from '@thom/folio-domain/lib/result'
import type { Project } from '../domain/project'

type ProjectFilter = {
	readonly domainId?: string
	readonly includeArchived?: boolean
	readonly search?: string
	readonly limit?: number
	readonly offset?: number
}

type ProjectsPort = {
	readonly list: (filter?: ProjectFilter) => Promise<Result<readonly Project[]>>
	readonly get: (ref: string) => Promise<Result<Project>>
}

export type { ProjectFilter, ProjectsPort }
