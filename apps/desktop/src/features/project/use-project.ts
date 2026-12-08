import type { Safe } from '@thom/safe-return'
import { err, ok } from '@thom/safe-return'
import { type Accessor, createEffect } from 'solid-js'
import { fromPromise } from 'xstate'
import { type Container, useContainer } from '_/app/container'
import { useActor } from '_/app/actor/use-actor'
import { type ProjectData, projectMachine } from './project.machine'

const loadProject = async (container: Container, project: string): Promise<Safe<ProjectData, string>> => {
	const [tickets, entries, plans, decisions, feedback] = await Promise.all([
		container.tickets.list(project, { includeArchived: true }),
		container.entries.list(project, {}),
		container.plans.list(project),
		container.decisions.list(project, {}),
		container.feedback.list(project, {}),
	])
	if (!tickets.success) return err(tickets.error)
	if (!entries.success) return err(entries.error)
	if (!plans.success) return err(plans.error)
	if (!decisions.success) return err(decisions.error)
	if (!feedback.success) return err(feedback.error)

	return ok({
		tickets: tickets.data,
		entries: entries.data,
		plans: plans.data,
		decisions: decisions.data,
		feedback: feedback.data,
	})
}

const useProjectData = (project: Accessor<string>) => {
	const container = useContainer()
	const [snapshot, send] = useActor(
		projectMachine.provide({
			actors: {
				load: fromPromise(({ input }: { input: string }) => loadProject(container, input)),
			},
		}),
	)

	createEffect(
		() => project(),
		slug => send({ type: 'LOAD', project: slug }),
	)

	return { snapshot, send }
}

export { loadProject, useProjectData }
