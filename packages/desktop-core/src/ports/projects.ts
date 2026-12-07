import type { Safe } from '@thom/safe-return'
import type { Project } from '../domain/project'

const ProjectsError = {
	Unavailable: 'unavailable',
} as const

type ProjectsError = (typeof ProjectsError)[keyof typeof ProjectsError]

type ProjectsPort = {
	readonly list: () => Promise<Safe<readonly Project[], ProjectsError>>
}

export { ProjectsError }
export type { ProjectsPort }
