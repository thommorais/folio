import {
	DECISION_STATUSES,
	type Decision,
	type DecisionContent,
	type DecisionVersion,
} from '@thom/folio-domain/core/domain/decision'
import { userId } from '@thom/folio-domain/core/domain/project'
import type { DecisionsPort } from '@thom/folio-domain/core/ports/decisions'
import { err, ok, type Result } from '@thom/folio-domain/lib/result'
import { type ErrorResponse, tryCatch } from '@thom/folio-domain/lib/try-catch'
import { z } from '@thom/folio-domain/lib/zod'
import { getPocketBaseClient } from './client'

const DECISIONS = 'journ_decisions'
const BASE_PATH = '/api/folio'
const PAGE_SIZE = 500

const list = z
	.array(z.string())
	.nullish()
	.transform(items => items ?? [])

const optionSchema = z.object({ k: z.string(), text: z.string(), pros: list, cons: list })

const contentSchema = z.object({
	title: z.string(),
	context: z.string().default(''),
	drivers: list,
	options: z
		.array(optionSchema)
		.nullish()
		.transform(items => items ?? []),
	chosen: z.string().optional(),
	outcome: z.string().default(''),
	why: z.string().default(''),
	positive: list,
	negative: list,
	links: list,
})

const decisionSchema = z.object({
	id: z.string(),
	number: z.number(),
	ref: z.string(),
	slug: z.string(),
	status: z.enum(DECISION_STATUSES),
	version: z.number(),
	content: contentSchema,
	issue_id: z.string().optional(),
	interview_id: z.string().optional(),
	question_id: z.string().optional(),
	supersedes: z.string().optional(),
	superseded_by: z.string().optional(),
	decided_at: z.string().optional(),
	created_by: z.string().optional(),
	created_at: z.string(),
	updated_at: z.string(),
})

const versionSchema = z.object({
	version: z.number(),
	status: z.enum(DECISION_STATUSES),
	content: contentSchema,
	author: z.string().optional(),
	at: z.string(),
})

const toContent = (wire: z.infer<typeof contentSchema>): DecisionContent => ({
	title: wire.title,
	context: wire.context,
	drivers: wire.drivers,
	options: wire.options.map(option => ({ key: option.k, text: option.text, pros: option.pros, cons: option.cons })),
	chosen: wire.chosen || undefined,
	outcome: wire.outcome,
	why: wire.why,
	positive: wire.positive,
	negative: wire.negative,
	links: wire.links,
})

const toDecision = (wire: z.infer<typeof decisionSchema>): Decision => ({
	id: wire.id,
	number: wire.number,
	ref: wire.ref,
	slug: wire.slug,
	status: wire.status,
	version: wire.version,
	content: toContent(wire.content),
	issueId: wire.issue_id || undefined,
	interviewId: wire.interview_id || undefined,
	questionId: wire.question_id || undefined,
	supersedes: wire.supersedes || undefined,
	supersededBy: wire.superseded_by || undefined,
	decidedAt: wire.decided_at ? new Date(wire.decided_at) : undefined,
	createdBy: wire.created_by ? userId(wire.created_by) : undefined,
	createdAt: new Date(wire.created_at),
	updatedAt: new Date(wire.updated_at),
})

const toVersion = (wire: z.infer<typeof versionSchema>): DecisionVersion => ({
	version: wire.version,
	status: wire.status,
	content: toContent(wire.content),
	author: wire.author ? userId(wire.author) : undefined,
	at: new Date(wire.at),
})

const toWireContent = (content: DecisionContent) => ({
	title: content.title,
	context: content.context,
	drivers: content.drivers,
	options: content.options.map(option => ({ k: option.key, text: option.text, pros: option.pros, cons: option.cons })),
	...(content.chosen ? { chosen: content.chosen } : {}),
	outcome: content.outcome,
	why: content.why,
	positive: content.positive,
	negative: content.negative,
	links: content.links,
})

const message = (error: ErrorResponse): string => {
	const served = (error.originalError as { response?: { message?: unknown } } | undefined)?.response?.message
	return typeof served === 'string' && served ? served : error.message
}

const unexpected = () => err(new Error('The server sent an unexpected answer.'))

const decisionsPath = (project: string) => `${BASE_PATH}/projects/${encodeURIComponent(project)}/decisions`

const createDecisionsAdapter = (): DecisionsPort => {
	const client = getPocketBaseClient()

	const read = async <T>(path: string, failure: string, schema: z.ZodType<T>): Promise<Result<T>> => {
		const { data, error } = await tryCatch(client.send(path, { method: 'GET' }))
		if (error) return err(new Error(`${failure}: ${message(error)}`, { cause: error }))
		const parsed = schema.safeParse(data)
		return parsed.success ? ok(parsed.data) : unexpected()
	}

	return {
		list: async (project, options) => {
			const params = new URLSearchParams()
			if (options?.status) params.set('status', options.status)
			params.set('limit', String(PAGE_SIZE))
			const result = await read(
				`${decisionsPath(project)}?${params.toString()}`,
				'Failed to load the decisions',
				z.object({ decisions: z.array(decisionSchema) }),
			)
			return result.success ? ok(result.value.decisions.map(toDecision)) : result
		},
		get: async (project, number) => {
			const result = await read(`${decisionsPath(project)}/${number}`, 'Failed to load the decision', decisionSchema)
			return result.success ? ok(toDecision(result.value)) : result
		},
		versions: async (project, number) => {
			const result = await read(
				`${decisionsPath(project)}/${number}/versions`,
				'Failed to load the history',
				z.object({ versions: z.array(versionSchema) }),
			)
			return result.success ? ok(result.value.versions.map(toVersion)) : result
		},
		revise: async (project, number, content) => {
			const { data, error } = await tryCatch(
				client.send(`${decisionsPath(project)}/${number}`, { method: 'PATCH', body: { content: toWireContent(content) } }),
			)
			if (error) return err(new Error(`Could not save the revision: ${message(error)}`, { cause: error }))
			const parsed = decisionSchema.safeParse(data)
			return parsed.success ? ok(toDecision(parsed.data)) : unexpected()
		},
		setStatus: async (project, number, status) => {
			const { data, error } = await tryCatch(
				client.send(`${decisionsPath(project)}/${number}/status`, { method: 'POST', body: { status } }),
			)
			if (error) return err(new Error(`Could not change the status: ${message(error)}`, { cause: error }))
			const parsed = decisionSchema.safeParse(data)
			return parsed.success ? ok(toDecision(parsed.data)) : unexpected()
		},
	}
}

export { createDecisionsAdapter, DECISIONS }
