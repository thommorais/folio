import type { Safe } from '@thom/safe-return'
import type { Project } from '../domain/project'

const ProjectsError = {
	Invalid: 'invalid',
	Unavailable: 'unavailable',
} as const

type ProjectsError = (typeof ProjectsError)[keyof typeof ProjectsError]

type ProjectsPort = {
	readonly list: () => Promise<Safe<readonly Project[], ProjectsError>>
	readonly create: (name: string) => Promise<Safe<Project, ProjectsError>>
}

export { ProjectsError }
export type { ProjectsPort }
