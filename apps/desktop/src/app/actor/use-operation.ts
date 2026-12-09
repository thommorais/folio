import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'
import { useActor } from './use-actor'

// One in-flight operation per owner. Its result and failure belong to the actor.
const useOperation = <Input, Output, Failure extends string>(
	run: (input: Input) => Promise<Safe<Output, Failure>>,
	unavailable: Failure,
	onSuccess?: (value: Output, input: Input) => void,
) => {
	type Context = { input?: Input; value?: Output; error?: Failure }
	type Event = { type: 'RUN'; input: Input } | { type: 'RESET' }
	const machine = setup({
		types: { context: {} as Context, events: {} as Event },
		actors: { run: fromPromise(({ input }: { input: { request: Input } }) => run(input.request)) },
	}).createMachine({
		initial: 'idle',
		context: {},
		on: {
			RUN: { target: '.pending', actions: assign({ input: ({ event }) => event.input, error: undefined }) },
			RESET: { target: '.idle', actions: assign({ error: undefined, value: undefined }) },
		},
		states: {
			idle: {},
			pending: {
				on: { RUN: {}, RESET: {} },
				invoke: {
					src: 'run',
					input: ({ context }) => ({ request: context.input! }),
					onDone: [
						{
							guard: ({ event }) => event.output.success,
							target: 'done',
							actions: [
								assign({ value: ({ event }) => (event.output.success ? event.output.data : undefined) }),
								({ context, event }) => {
									if (event.output.success) onSuccess?.(event.output.data, context.input!)
								},
							],
						},
						{
							target: 'failed',
							actions: assign({ error: ({ event }) => (event.output.success ? undefined : event.output.error) }),
						},
					],
					onError: { target: 'failed', actions: assign({ error: () => unavailable }) },
				},
			},
			done: {},
			failed: {},
		},
	})
	const [state, send] = useActor(machine)
	return {
		run: (input: Input) => send({ type: 'RUN', input }),
		reset: () => send({ type: 'RESET' }),
		pending: () => state().matches('pending'),
		done: () => state().matches('done'),
		value: () => state().context.value,
		error: () => state().context.error,
	}
}

export { useOperation }
