import { onSettled } from 'solid-js'
import type { Decision } from '@thom/desktop-core/domain/decision'
import type { DecisionAction } from '@thom/desktop-core/ports/decisions'
import { useOperation } from '_/app/actor/use-operation'
import { useContainer } from '_/app/container'

const useDecision = (project: string, number: number, onSaved: (project: string, decision: Decision) => void) => {
	const { decisions } = useContainer()
	const history = useOperation(() => decisions.versions(project, number), 'unavailable')
	onSettled(() => history.run(undefined))
	const change = useOperation(async (action: DecisionAction) => {
		const result = await decisions.setStatus(project, number, action)
		if (result.success) onSaved(project, result.data)
		return result
	}, 'unavailable')
	return { versions: history.value, act: change.run, acting: change.pending, error: change.error }
}
export { useDecision }
