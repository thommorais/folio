import type { Entry } from '@thom/desktop-core/domain/entry'
import { createSignal } from 'solid-js'
import { useOperation } from '_/app/actor/use-operation'
import { useContainer } from '_/app/container'

const useDocumentEditor = (project: string, onSaved: (project: string, entry: Entry) => void) => {
	const { entries } = useContainer()
	const [editing, setEditing] = createSignal(false)
	const [draft, setDraft] = createSignal('')
	const operation = useOperation(
		async ({ id, body }: { id: string; body: string }) => {
			const result = await entries.save(project, id, body)
			if (result.success) onSaved(project, result.data)
			return result
		},
		'unavailable',
		() => setEditing(false),
	)

	const start = (entry: Entry) => {
		operation.reset()
		setDraft(entry.body)
		setEditing(true)
	}
	return {
		editing,
		draft,
		setDraft,
		start,
		cancel: () => setEditing(false),
		save: (entry: Entry) => operation.run({ id: entry.id, body: draft() }),
		saving: operation.pending,
		saveError: operation.error,
	}
}

export { useDocumentEditor }
