import { err, ok } from '@thom/safe-return'
import { ProjectsError, type ProjectsPort } from '@thom/desktop-core/ports/projects'
import { type ProjectDto, toProject } from './dto'
import { call, type Invoke } from './invoke'

const createTauriProjects = (invoke: Invoke): ProjectsPort => ({
	list: async () => {
		const result = await call<ProjectDto[]>(invoke, 'list_projects')
		return result.success ? ok(result.data.map(toProject)) : err(ProjectsError.Unavailable)
	},
	create: async name => {
		const result = await call<ProjectDto>(invoke, 'create_project', { name })
		if (result.success) return ok(toProject(result.data))
		return err(result.error === 'invalid' ? ProjectsError.Invalid : ProjectsError.Unavailable)
	},
})

export { createTauriProjects }
