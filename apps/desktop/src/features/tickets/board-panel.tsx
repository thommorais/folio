import type { JSX } from '@solidjs/web'
import { createEffect, onSettled } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { X } from '_/assets/phosphor'
import { IconButton } from '_/components/ui/icon-button'
import { modalOpen } from '_/components/ui/modal'

const cardOf = (slug: string) => document.querySelector<HTMLElement>(`[data-card="${CSS.escape(slug)}"]`)

const isField = (target: EventTarget | null) =>
	target instanceof HTMLElement && target.closest('input, textarea, select, [contenteditable="true"]') !== null

const BoardPanel = (props: { readonly slug: string; readonly onClose: () => void; readonly children: JSX.Element }) => {
	const content = useIntlayer('tickets')
	let panel: HTMLElement | undefined
	let shown: string | undefined

	createEffect(
		() => props.slug,
		slug => {
			shown = slug
			cardOf(slug)?.scrollIntoView?.({ block: 'nearest', inline: 'nearest' })
		},
	)

	onSettled(() => {
		panel?.focus({ preventScroll: true })
		const onKey = (event: KeyboardEvent) => {
			if (event.key !== 'Escape' || event.defaultPrevented || modalOpen() || isField(event.target)) return
			event.preventDefault()
			props.onClose()
		}
		window.addEventListener('keydown', onKey)
		return () => {
			window.removeEventListener('keydown', onKey)
			if (shown !== undefined) cardOf(shown)?.focus({ preventScroll: true })
		}
	})

	return (
		<aside
			ref={element => {
				panel = element
			}}
			tabindex={-1}
			aria-label={content.ticketPanel.value}
			class='border-line bg-canvas focus-bare motion-safe:animate-folio-panel absolute inset-y-0 right-0 z-20 flex w-160 max-w-full border-l shadow-2xl'
		>
			{props.children}
			<IconButton
				icon={X}
				label={content.closePanel.value}
				class='absolute top-2.5 right-3 z-20'
				onClick={() => props.onClose()}
			/>
		</aside>
	)
}

export { BoardPanel }
