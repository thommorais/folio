import { ProjectsError, type ProjectsPort } from '@thom/desktop-core/ports/projects'
import { err, ok } from '@thom/safe-return'
import { type ProjectDto, toProject } from './dto'
import { type CallFailure, call, type Invoke } from './invoke'

const toProjectsError = (failure: CallFailure): ProjectsError =>
	failure === 'not-found'
		? ProjectsError.NotFound
		: failure === 'invalid'
			? ProjectsError.Invalid
			: ProjectsError.Unavailable

const createTauriProjects = (invoke: Invoke): ProjectsPort => ({
	list: async () => {
		const result = await call<ProjectDto[]>(invoke, 'list_projects')
		return result.success ? ok(result.data.map(toProject)) : err(toProjectsError(result.error))
	},
	create: async name => {
		const result = await call<ProjectDto>(invoke, 'create_project', { name })
		return result.success ? ok(toProject(result.data)) : err(toProjectsError(result.error))
	},
	rename: async (project, name) => {
		const result = await call<ProjectDto>(invoke, 'rename_project', { project, name })
		return result.success ? ok(toProject(result.data)) : err(toProjectsError(result.error))
	},
	describe: async (project, description) => {
		const result = await call<ProjectDto>(invoke, 'describe_project', { project, description })
		return result.success ? ok(toProject(result.data)) : err(toProjectsError(result.error))
	},
	setArchived: async (project, archived) => {
		const result = await call<ProjectDto>(invoke, 'archive_project', { project, archived })
		return result.success ? ok(toProject(result.data)) : err(toProjectsError(result.error))
	},
})

export { createTauriProjects }
