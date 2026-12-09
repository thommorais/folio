import { type Accessor, createSignal, onCleanup } from 'solid-js'
import {
	type Actor,
	type ActorOptions,
	type AnyActorLogic,
	type AnyActorRef,
	type ConditionalRequired,
	createActor,
	type IsNotNever,
	type RequiredActorOptionsKeys,
	type SnapshotFrom,
} from 'xstate'

type ActorOptionsArgs<TLogic extends AnyActorLogic> = ConditionalRequired<
	[options?: ActorOptions<TLogic> & { [K in RequiredActorOptionsKeys<TLogic>]: unknown }],
	IsNotNever<RequiredActorOptionsKeys<TLogic>>
>

type UseActorResult<TLogic extends AnyActorLogic> = readonly [
	snapshot: Accessor<SnapshotFrom<TLogic>>,
	send: Actor<TLogic>['send'],
	actorRef: Actor<TLogic>,
]

const useActor = <TLogic extends AnyActorLogic>(
	logic: TLogic,
	...options: ActorOptionsArgs<TLogic>
): UseActorResult<TLogic> => {
	const actorRef = createActor(logic, ...options).start()
	const [snapshot, setSnapshot] = createSignal<SnapshotFrom<TLogic>>(actorRef.getSnapshot())
	const subscription = actorRef.subscribe(next => setSnapshot(() => next))

	let disposed = false
	onCleanup(() => {
		disposed = true
		subscription.unsubscribe()
		actorRef.stop()
	})

	const send: Actor<TLogic>['send'] = event => {
		if (!disposed) actorRef.send(event)
	}
	return [snapshot, send, actorRef]
}

const useSelector = <TActor extends AnyActorRef, TSelected>(
	actorRef: TActor,
	selector: (snapshot: SnapshotFrom<TActor>) => TSelected,
	compare: (a: TSelected, b: TSelected) => boolean = Object.is,
): Accessor<TSelected> => {
	const [selected, setSelected] = createSignal<TSelected>(() => selector(actorRef.getSnapshot()), { equals: compare })

	const subscription = actorRef.subscribe(next => setSelected(() => selector(next)))
	onCleanup(() => subscription.unsubscribe())

	return selected
}

export { useActor, useSelector }
export type { UseActorResult }
