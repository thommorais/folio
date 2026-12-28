import type { JSX } from '@solidjs/web'
import { onSettled } from 'solid-js'
import { cn } from 'tailwind-variants'

type ModalProps = {
	readonly label: string
	readonly onClose: () => void
	readonly class?: string
	readonly scrimClass?: string
	readonly children: JSX.Element
}

const modalOpen = (): boolean => document.querySelector('dialog[open]') !== null

const Modal = (props: ModalProps) => {
	const opener = document.activeElement
	let dialog: HTMLDialogElement | undefined
	let pressedOutside = false

	onSettled(() => {
		const element = dialog
		if (element === undefined) return
		element.showModal()
		element.querySelector<HTMLElement>('[autofocus]')?.focus()
		return () => {
			element.close()
			if (opener instanceof HTMLElement && opener.isConnected) opener.focus()
		}
	})

	return (
		<dialog
			ref={element => {
				dialog = element
			}}
			role='dialog'
			aria-modal='true'
			aria-label={props.label}
			class={cn(
				'bg-scrim text-fg fixed inset-0 m-0 h-full max-h-none w-full max-w-none overflow-hidden backdrop:bg-transparent',
				props.scrimClass,
			)}
			onPointerDown={event => {
				pressedOutside = event.target === event.currentTarget
			}}
			onClick={event => {
				if (pressedOutside && event.target === event.currentTarget) props.onClose()
			}}
			onCancel={event => {
				event.preventDefault()
				props.onClose()
			}}
			onKeyDown={event => {
				if (event.key !== 'Escape' || event.defaultPrevented) return
				event.preventDefault()
				props.onClose()
			}}
		>
			<div class={cn('border-field bg-overlay rounded-lg flex flex-col shadow-2xl', props.class)}>{props.children}</div>
		</dialog>
	)
}

export { Modal, modalOpen }
