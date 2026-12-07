import { type Accessor, createSignal, onSettled } from 'solid-js'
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

	onSettled(() => () => {
		subscription.unsubscribe()
		actorRef.stop()
	})

	return [snapshot, event => actorRef.send(event), actorRef]
}

const useSelector = <TActor extends AnyActorRef, TSelected>(
	actorRef: TActor,
	selector: (snapshot: SnapshotFrom<TActor>) => TSelected,
	compare: (a: TSelected, b: TSelected) => boolean = Object.is,
): Accessor<TSelected> => {
	const [selected, setSelected] = createSignal<TSelected>(() => selector(actorRef.getSnapshot()), { equals: compare })

	onSettled(() => {
		const subscription = actorRef.subscribe(next => setSelected(() => selector(next)))

		return () => subscription.unsubscribe()
	})

	return selected
}

export { useActor, useSelector }
export type { UseActorResult }
