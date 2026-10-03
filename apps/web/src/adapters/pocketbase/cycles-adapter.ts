import type { Cycle, Phase } from '_/core/domain/cycle'
import { cycleId as toCycleId } from '_/core/domain/cycle'
import { projectId as toProjectId, userId as toUserId } from '_/core/domain/project'
import { issueId as toIssueId } from '_/core/domain/issue'
import type { CycleFilter, CyclesPort } from '_/core/ports/cycles'
import type { Unsubscribe } from '_/core/ports/subscription'
import { err, ok, type Result } from '_/lib/result'
import { tryCatch } from '_/lib/try-catch'
import { Collections, type JournCyclesResponse } from '_/pocketbase-types'
import type { ActionEvent } from '_/types'
import { getPocketBaseClient } from './client'
import { keyed } from './request-key'
import { filterFor } from './filter-builder'
import { paginate } from './paginate'

type CycleRecord = JournCyclesResponse

type CycleColumns = {
	'project.slug': string
	issue: string
	map: string
}

const message = (error: unknown): string => (error instanceof Error ? error.message : 'Unknown error')

const toCycle = (record: CycleRecord): Cycle => ({
	id: toCycleId(record.id),
	projectId: toProjectId(record.project),
	ticketId: toIssueId(record.issue),
	ordinal: record.ordinal ?? 0,
	phase: record.phase as Phase,
	resolution: record.resolution ?? '',
	mapId: record.map ? toIssueId(record.map) : undefined,
	createdBy: record.created_by ? toUserId(record.created_by) : undefined,
	createdAt: new Date(record.created),
	updatedAt: new Date(record.updated),
	closedAt: record.closed_at ? new Date(record.closed_at) : undefined,
})

const columns = (project: string, filter: CycleFilter) =>
	filterFor<CycleColumns>()([
		{ field: 'project.slug', comparator: 'eq', value: project },
		{ field: 'issue', comparator: 'eq', value: filter.ticketId },
		{ field: 'map', comparator: 'eq', value: filter.mapId },
	])

export const createCyclesAdapter = (): CyclesPort => {
	const client = getPocketBaseClient()
	const collection = client.collection(Collections.JournCycles)

	const send = async (path: string, method: 'POST' | 'PATCH', body?: Record<string, unknown>): Promise<Result<void>> => {
		const { error } = await tryCatch(client.send(path, { method, body }))

		return error ? err(new Error(error.message, { cause: error })) : ok(undefined)
	}

	return {
		open: ticketId => send(`/api/folio/issues/${encodeURIComponent(ticketId)}/cycles`, 'POST'),

		advance: (cycleId, phase) => send(`/api/folio/cycles/${encodeURIComponent(cycleId)}`, 'PATCH', { phase }),

		resolve: (cycleId, resolution) =>
			send(`/api/folio/cycles/${encodeURIComponent(cycleId)}`, 'PATCH', { resolution }),

		list: async (project, filter = {}): Promise<Result<readonly Cycle[]>> => {
			const { expr, params } = columns(project, filter)

			const { data, error } = await tryCatch(
				paginate<CycleRecord>(
					collection,
					filter,
					keyed('cycles.list', {
						filter: client.filter(expr, params),
						sort: 'ordinal',
					}),
				),
			)

			return error ? err(new Error(`Failed to list cycles: ${error.message}`, { cause: error })) : ok(data.map(toCycle))
		},

		subscribeToList: async (project, update, filter = {}): Promise<Result<Unsubscribe>> => {
			const { expr, params } = columns(project, filter)

			try {
				const unsubscribe = await collection.subscribe<CycleRecord>(
					'*',
					event => {
						update(toCycle(event.record), event.action as ActionEvent)
					},
					{ filter: client.filter(expr, params) },
				)

				return ok(unsubscribe)
			} catch (error) {
				return err(new Error(`Failed to subscribe to cycles: ${message(error)}`))
			}
		},
	}
}
