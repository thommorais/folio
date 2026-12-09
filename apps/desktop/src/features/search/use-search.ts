import type { SearchHit, SearchKind } from '@thom/desktop-core/domain/search'
import type { SearchPort } from '@thom/desktop-core/ports/search'
import { assign, fromPromise, setup } from 'xstate'
import { useActor } from '_/app/actor/use-actor'
import { useContainer } from '_/app/container'

type Query = { text: string; kind?: SearchKind }
const createSearchMachine = (search: SearchPort) =>
	setup({
		types: {
			context: {} as { query: Query; hits: readonly SearchHit[] },
			events: {} as { type: 'QUERY'; query: Query },
		},
		actors: {
			search: fromPromise(({ input }: { input: Query }) =>
				search.query(input.text, input.kind ? { kind: input.kind } : {}),
			),
		},
	}).createMachine({
		initial: 'idle',
		context: { query: { text: '' }, hits: [] },
		on: {
			QUERY: [
				{
					guard: ({ event }) => !event.query.text,
					target: '.idle',
					actions: assign({ query: ({ event }) => event.query, hits: [] }),
				},
				{ target: '.debouncing', reenter: true, actions: assign({ query: ({ event }) => event.query, hits: [] }) },
			],
		},
		states: {
			idle: {},
			debouncing: { after: { 120: 'searching' } },
			searching: {
				invoke: {
					src: 'search',
					input: ({ context }) => context.query,
					onDone: [
						{
							guard: ({ event }) => event.output.success,
							target: 'ready',
							actions: assign({ hits: ({ event }) => (event.output.success ? event.output.data : []) }),
						},
						{ target: 'failed' },
					],
					onError: 'failed',
				},
			},
			ready: {},
			failed: {},
		},
	})

const useSearch = () => {
	const { search } = useContainer()
	const [state, send] = useActor(createSearchMachine(search))
	return {
		search: (text: string, kind?: SearchKind) => send({ type: 'QUERY', query: { text: text.trim(), kind } }),
		hits: () => state().context.hits,
		pending: () => state().matches('debouncing') || state().matches('searching'),
		failed: () => state().matches('failed'),
	}
}
export { useSearch }
