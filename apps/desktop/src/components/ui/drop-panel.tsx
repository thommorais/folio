import type { JSX } from '@solidjs/web'
import { createEffect, createSignal, Show } from 'solid-js'
import { cn } from 'tailwind-variants'
import { modalOpen } from './modal'

type Trigger = {
	readonly open: () => boolean
	readonly toggle: () => void
}

type DropPanelProps = {
	readonly label: string
	readonly trigger: (trigger: Trigger) => JSX.Element
	readonly class?: string
	readonly children: JSX.Element
}

const DropPanel = (props: DropPanelProps) => {
	const [open, setOpen] = createSignal(false)
	let root: HTMLDivElement | undefined

	const outside = (target: EventTarget | null) => target instanceof Node && root?.contains(target) === false

	createEffect(
		() => open(),
		shown => {
			if (!shown) return
			const onPointerDown = (event: PointerEvent) => {
				if (outside(event.target)) setOpen(false)
			}
			const onKeyDown = (event: KeyboardEvent) => {
				if (event.key !== 'Escape' || modalOpen()) return
				event.preventDefault()
				setOpen(false)
				root?.querySelector('button')?.focus()
			}
			document.addEventListener('pointerdown', onPointerDown)
			document.addEventListener('keydown', onKeyDown)
			return () => {
				document.removeEventListener('pointerdown', onPointerDown)
				document.removeEventListener('keydown', onKeyDown)
			}
		},
	)

	return (
		<div
			ref={element => {
				root = element
			}}
			class='relative'
			onFocusOut={event => {
				if (outside(event.relatedTarget)) setOpen(false)
			}}
		>
			{props.trigger({ open, toggle: () => setOpen(shown => !shown) })}
			<Show when={open()}>
				<div
					role='group'
					aria-label={props.label}
					class={cn(
						'border-field bg-overlay rounded-lg motion-safe:animate-folio-open absolute top-8 left-0 z-20 flex flex-col border shadow-lg',
						props.class,
					)}
				>
					{props.children}
				</div>
			</Show>
		</div>
	)
}

export { DropPanel }
