import { useLiveCollection } from '@thom/pb/realtime'
import type { Decision, DecisionVersion } from '@thom/folio-domain/core/domain/decision'
import { Status } from '@thom/folio-domain/lib/async-status'
import { err, ok } from '@thom/folio-domain/lib/result'
import { useContainer } from './container'
import { useSignaled, useSignaledList } from './realtime/use-signaled-list'

type DecisionsState =
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly decisions: readonly Decision[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

type DecisionDetail = {
	readonly decision: Decision
	readonly versions: readonly DecisionVersion[]
	readonly refOf: (id: string | undefined) => Decision | undefined
}

type DecisionState =
	| { readonly status: typeof Status.Loading }
	| ({ readonly status: typeof Status.Ready } & DecisionDetail)
	| { readonly status: typeof Status.Failed; readonly message: string }

const useDecisionChanges = (ref: string) => {
	const { live } = useContainer()
	return useLiveCollection(live.decisions.source, live.decisions.options(ref)).state
}

const useDecisions = (ref: string): DecisionsState => {
	const { decisions } = useContainer()
	const changes = useDecisionChanges(ref)

	const state = useSignaledList<Decision>({
		load: () => decisions.list(ref),
		deps: [ref, decisions],
		signals: [changes],
	})

	return state.status === Status.Ready ? { status: Status.Ready, decisions: state.data } : state
}

const useDecision = (ref: string, number: number): DecisionState => {
	const { decisions } = useContainer()
	const changes = useDecisionChanges(ref)

	const state = useSignaled<DecisionDetail>({
		load: async () => {
			const [all, versions] = await Promise.all([decisions.list(ref), decisions.versions(ref, number)])
			if (!all.success) return all
			if (!versions.success) return versions
			const decision = all.value.find(entry => entry.number === number)
			if (!decision) return err(new Error('This decision does not exist in the project.'))
			const byId = new Map(all.value.map(entry => [entry.id, entry]))
			return ok({ decision, versions: versions.value, refOf: id => (id ? byId.get(id) : undefined) })
		},
		deps: [ref, number, decisions],
		signals: [changes],
	})

	return state.status === Status.Ready ? { status: Status.Ready, ...state.data } : state
}

export { useDecision, useDecisions }
export type { DecisionDetail }
