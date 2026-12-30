import { createEffect, createMemo, createSignal, onSettled, Show } from 'solid-js'
import { fitMiddle } from './fit-middle'

const MiddleTruncate = (props: { readonly text: string }) => {
	let box: HTMLSpanElement | undefined
	const [room, setRoom] = createSignal<{ readonly width: number; readonly full: number; readonly font: string }>()
	const context = document.createElement('canvas').getContext('2d')

	const read = () => {
		if (box) setRoom({ width: box.clientWidth, full: box.scrollWidth, font: getComputedStyle(box).font })
	}

	createEffect(
		() => props.text,
		() => queueMicrotask(read),
	)

	onSettled(() => {
		const element = box
		if (!element) return
		const observer = new ResizeObserver(read)
		observer.observe(element)
		void document.fonts?.ready.then(read)
		return () => observer.disconnect()
	})

	const shown = createMemo(() => {
		const space = room()
		if (!context || !space?.width || space.full <= space.width) return props.text
		context.font = space.font
		const measure = (value: string) => context.measureText(value).width
		const drawn = measure(props.text) / space.full
		return fitMiddle(props.text, space.width * drawn, measure)
	})

	return (
		<span
			ref={element => {
				box = element
			}}
			title={props.text}
			data-text={props.text}
			class='relative min-w-0 overflow-hidden whitespace-pre before:invisible before:content-[attr(data-text)]'
		>
			<span class='absolute inset-0'>
				<Show when={shown() !== props.text} fallback={props.text}>
					<span class='sr-only'>{props.text}</span>
					<span aria-hidden='true'>{shown()}</span>
				</Show>
			</span>
		</span>
	)
}

export { MiddleTruncate }
