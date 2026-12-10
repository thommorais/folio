import { KnowledgeError, type KnowledgePort } from '@thom/desktop-core/ports/knowledge'
import { err, ok } from '@thom/safe-return'
import { type KnowledgeDto, toKnowledge } from './dto'
import { type CallFailure, call, type Invoke } from './invoke'

const toKnowledgeError = (failure: CallFailure): KnowledgeError =>
	failure === 'not-found'
		? KnowledgeError.NotFound
		: failure === 'invalid'
			? KnowledgeError.Invalid
			: KnowledgeError.Unavailable

const createTauriKnowledge = (invoke: Invoke): KnowledgePort => ({
	list: async () => {
		const result = await call<KnowledgeDto[]>(invoke, 'list_knowledge')
		return result.success ? ok(result.data.map(toKnowledge)) : err(toKnowledgeError(result.error))
	},
	get: async reference => {
		const result = await call<KnowledgeDto>(invoke, 'show_knowledge', { reference })
		return result.success ? ok(toKnowledge(result.data)) : err(toKnowledgeError(result.error))
	},
	create: async draft => {
		const result = await call<KnowledgeDto>(invoke, 'create_knowledge', { draft })
		return result.success ? ok(toKnowledge(result.data)) : err(toKnowledgeError(result.error))
	},
	update: async (reference, draft) => {
		const result = await call<KnowledgeDto>(invoke, 'update_knowledge', { reference, draft })
		return result.success ? ok(toKnowledge(result.data)) : err(toKnowledgeError(result.error))
	},
})

export { createTauriKnowledge }
