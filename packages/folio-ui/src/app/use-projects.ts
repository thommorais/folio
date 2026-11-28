import { useLiveCollection } from '@thom/pb/realtime'
import type { Project } from '@thom/folio-domain/core/domain/project'
import type { ProjectFilter } from '@thom/folio-domain/core/ports/projects'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useContainer } from './container'
import { toAsyncState } from './realtime/live-state'

type ProjectsState =
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly projects: readonly Project[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

const useProjects = (filter: ProjectFilter = {}, skip = false): ProjectsState => {
	const { live } = useContainer()
	const state = toAsyncState(useLiveCollection(live.projects.source, { ...live.projects.options(filter), skip }).state)

	return state.status === Status.Ready ? { status: Status.Ready, projects: state.data } : state
}

export { useProjects }
