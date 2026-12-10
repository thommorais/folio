import type { Safe } from '@thom/safe-return'
import { err, ok } from '@thom/safe-return'
import { type Accessor, createEffect, createMemo } from 'solid-js'
import { fromPromise } from 'xstate'
import { type Container, useContainer } from '_/app/container'
import { useActor } from '_/app/actor/use-actor'
import { useDataRefresh } from '_/app/refresh'
import { type ProjectData, projectMachine } from './project.machine'

const loadProject = async (
	container: Container,
	project: string,
	fields: readonly (keyof ProjectData)[],
): Promise<Safe<ProjectData, string>> => {
	const [tickets, entries, plans, decisions, feedback] = await Promise.all([
		fields.includes('tickets') ? container.tickets.list(project, { includeArchived: true }) : ok([]),
		fields.includes('entries') ? container.entries.list(project, {}) : ok([]),
		fields.includes('plans') ? container.plans.list(project) : ok([]),
		fields.includes('decisions') ? container.decisions.list(project, {}) : ok([]),
		fields.includes('feedback') ? container.feedback.list(project, {}) : ok([]),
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

const useProjectData = <Field extends keyof ProjectData>(project: Accessor<string>, fields: readonly Field[]) => {
	const container = useContainer()
	const [snapshot, send] = useActor(
		projectMachine.provide({
			actors: {
				load: fromPromise(({ input }: { input: string }) => loadProject(container, input, fields)),
			},
		}),
	)

	createEffect(
		() => project(),
		slug => send({ type: 'LOAD', project: slug }),
	)
	useDataRefresh(() => send({ type: 'RETRY' }))

	const data = createMemo((): Pick<ProjectData, Field> | undefined => snapshot().context.data)
	const status = createMemo(() => snapshot().value)
	return {
		data,
		loading: () => status() === 'loading' || status() === 'idle',
		failed: () => status() === 'failed',
		ready: () => status() === 'ready',
		retry: () => send({ type: 'RETRY' }),
		send,
	}
}

export { useProjectData }
