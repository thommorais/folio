import type { JSX } from '@solidjs/web'
import { createSignal, onCleanup } from 'solid-js'
import { cn } from 'tailwind-variants'

const clamp = (value: number, min: number, max: number): number => Math.min(max, Math.max(min, value))

const STORAGE_PREFIX = 'folio.panel.'
const KEYBOARD_STEP = 16
const KEYBOARD_STEP_LARGE = 64

type PanelOptions = {
	readonly key: string
	readonly min: number
	readonly max: number
	readonly inset?: string
}

type PanelWidth = {
	readonly width: () => number | undefined
	readonly style: () => JSX.CSSProperties
	readonly preview: (width: number) => void
	readonly commit: (width: number) => void
	readonly reset: () => void
	readonly min: number
	readonly max: number
	readonly inset?: string
}

const storageKey = (key: string): string => `${STORAGE_PREFIX}${key}`

const storedWidth = (options: PanelOptions): number | undefined => {
	const raw = window.localStorage.getItem(storageKey(options.key))
	if (raw === null) return undefined
	const value = Number.parseInt(raw, 10)
	return Number.isFinite(value) ? clamp(value, options.min, options.max) : undefined
}

/**
 * A panel width the user can drag. `undefined` means "no choice yet": the panel
 * keeps its responsive CSS width until the first drag or keyboard nudge.
 */
const createPanelWidth = (options: PanelOptions): PanelWidth => {
	const [width, setWidth] = createSignal<number | undefined>(storedWidth(options))

	return {
		width,
		min: options.min,
		max: options.max,
		...(options.inset ? { inset: options.inset } : {}),
		style: () => {
			const value = width()
			if (value === undefined) return {}
			return { width: options.inset ? `calc(${value}px + var(${options.inset}, 0px))` : `${value}px` }
		},
		preview: next => setWidth(clamp(next, options.min, options.max)),
		commit: next => {
			const value = clamp(next, options.min, options.max)
			setWidth(value)
			window.localStorage.setItem(storageKey(options.key), String(value))
		},
		reset: () => {
			setWidth(undefined)
			window.localStorage.removeItem(storageKey(options.key))
		},
	}
}

type ResizeHandleProps = {
	readonly edge: 'left' | 'right'
	readonly label: string
	readonly panel: PanelWidth
	readonly class?: string
}

/**
 * The draggable border between two panels. It sits on the panel edge named by
 * `edge` and must be a direct child of that panel, which it measures on the
 * first interaction.
 */
const ResizeHandle = (props: ResizeHandleProps) => {
	const [dragging, setDragging] = createSignal(false)
	let restoreBody: (() => void) | undefined

	const measure = (panel: HTMLElement): number => {
		const inset = props.panel.inset ? Number.parseFloat(getComputedStyle(panel).getPropertyValue(props.panel.inset)) : 0
		return panel.getBoundingClientRect().width - (Number.isFinite(inset) ? inset : 0)
	}

	const currentWidth = (handle: HTMLElement): number =>
		props.panel.width() ?? (handle.parentElement ? measure(handle.parentElement) : props.panel.min)

	const stopDragging = () => {
		restoreBody?.()
		restoreBody = undefined
		setDragging(false)
	}

	onCleanup(() => restoreBody?.())

	const begin: JSX.EventHandler<HTMLDivElement, PointerEvent> = event => {
		if (event.button !== 0) return
		event.preventDefault()
		const startX = event.clientX
		const startWidth = currentWidth(event.currentTarget)
		setDragging(true)

		const body = document.body.style
		const previous = { cursor: body.cursor, userSelect: body.userSelect }
		body.cursor = 'col-resize'
		body.userSelect = 'none'
		restoreBody = () => {
			body.cursor = previous.cursor
			body.userSelect = previous.userSelect
		}

		let latest = startWidth
		let moved = false
		const move = (moveEvent: PointerEvent) => {
			const delta = moveEvent.clientX - startX
			latest = startWidth + (props.edge === 'right' ? delta : -delta)
			if (delta !== 0) moved = true
			props.panel.preview(latest)
		}
		const end = () => {
			window.removeEventListener('pointermove', move)
			window.removeEventListener('pointerup', end)
			window.removeEventListener('pointercancel', end)
			if (moved) props.panel.commit(latest)
			stopDragging()
		}
		window.addEventListener('pointermove', move)
		window.addEventListener('pointerup', end)
		window.addEventListener('pointercancel', end)
	}

	const nudge: JSX.EventHandler<HTMLDivElement, KeyboardEvent> = event => {
		const direction = props.edge === 'right' ? 1 : -1
		const step = event.shiftKey ? KEYBOARD_STEP_LARGE : KEYBOARD_STEP
		if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') {
			event.preventDefault()
			const delta = (event.key === 'ArrowRight' ? step : -step) * direction
			const next = currentWidth(event.currentTarget) + delta
			props.panel.preview(next)
			props.panel.commit(next)
			return
		}
		if (event.key === 'Home' || event.key === 'End') {
			event.preventDefault()
			const next = event.key === 'Home' ? props.panel.min : props.panel.max
			props.panel.preview(next)
			props.panel.commit(next)
		}
	}

	const value = () => {
		const width = props.panel.width()
		return width === undefined ? undefined : Math.round(width)
	}

	return (
		<div
			role='separator'
			aria-orientation='vertical'
			aria-label={props.label}
			aria-valuemin={props.panel.min}
			aria-valuemax={props.panel.max}
			aria-valuenow={value()}
			tabindex={0}
			class={cn(
				'group focus-visible:outline-fg/50 absolute inset-y-0 z-20 w-1.5 touch-none cursor-col-resize outline-none focus-visible:outline-1',
				props.edge === 'right' ? '-right-[3px]' : '-left-[3px]',
				props.class,
			)}
			onPointerDown={begin}
			onKeyDown={nudge}
			onDblClick={() => props.panel.reset()}
		>
			<span
				class={cn(
					'pointer-events-none absolute inset-y-0 left-1/2 w-px -translate-x-1/2 transition-colors',
					dragging() ? 'bg-fg/50' : 'bg-transparent group-hover:bg-line group-focus-visible:bg-fg/30',
				)}
			/>
		</div>
	)
}

export { createPanelWidth, ResizeHandle }
export type { PanelWidth }
