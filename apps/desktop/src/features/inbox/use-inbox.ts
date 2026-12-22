import type { InboxPort } from '@thom/desktop-core/ports/inbox'
import { ok } from '@thom/safe-return'
import { createMemo } from 'solid-js'
import { fromPromise } from 'xstate'
import { useActor } from '_/app/actor/use-actor'
import { useContainer } from '_/app/container'
import { inboxMachine } from './inbox.machine'

const useWorkspaceInbox = () => {
	const { inbox, inboxRead } = useContainer()
	const [state, send] = useActor(
		inboxMachine.provide({
			actors: {
				load: fromPromise(async (): ReturnType<InboxPort['list']> => {
					const result = await inbox?.list()
					if (!result) return ok([])
					if (!result.success) return result
					const read = inboxRead.readIds()
					return ok(result.data.map(item => (item.unread && read.has(item.id) ? { ...item, unread: false } : item)))
				}),
			},
			actions: {
				persist: ({ event, self }) => {
					if (event.type !== 'MARK_READ') return
					const saved = inboxRead.markRead(event.ids)
					self.send(saved.success ? { type: 'READ_SAVED', ids: event.ids } : { type: 'READ_FAILED' })
				},
			},
		}),
	)
	const items = createMemo(() => state().context.items ?? [])
	const unread = createMemo(() => items().filter(item => item.unread))
	return {
		items,
		unread,
		available: inbox !== undefined,
		readFailed: () => state().context.readFailed,
		loaded: () => state().context.items !== undefined,
		loading: () => state().matches('loading') && state().context.items === undefined,
		failed: () => state().matches('failed'),
		refresh: () => send({ type: 'RETRY' }),
		markRead: (ids: readonly string[]) => send({ type: 'MARK_READ', ids }),
	}
}

export { useWorkspaceInbox }
