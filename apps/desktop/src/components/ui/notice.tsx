import type { JSX } from '@solidjs/web'
import { createContext, createEffect, createSignal, Show, useContext } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { X } from '_/assets/phosphor'
import { Icon } from '_/components/icon'

const NOTICE_MS = 8000

type Notice = {
	readonly text: string
	readonly undo?: () => void
}

type Notify = (notice: Notice) => void

const NoticeContext = createContext<Notify>()

const useNotify = (): Notify => useContext(NoticeContext)

const NoticeProvider = (props: { readonly children: JSX.Element }) => {
	const content = useIntlayer('notice')
	const [notice, setNotice] = createSignal<Notice>()
	const [held, setHeld] = createSignal(false)
	const [hidden, setHidden] = createSignal(false)

	const close = () => {
		setNotice(undefined)
		setHeld(false)
	}

	createEffect(
		() => (held() || hidden() ? undefined : notice()),
		running => {
			if (running === undefined) return
			const timer = setTimeout(close, NOTICE_MS)
			return () => clearTimeout(timer)
		},
	)

	createEffect(
		() => notice() !== undefined,
		shown => {
			if (!shown) return
			const onVisibility = () => setHidden(document.visibilityState === 'hidden')
			onVisibility()
			document.addEventListener('visibilitychange', onVisibility)
			return () => document.removeEventListener('visibilitychange', onVisibility)
		},
	)

	return (
		<NoticeContext value={next => setNotice(next)}>
			{props.children}
			<div role='status' class='pointer-events-none fixed inset-x-0 bottom-5 z-40 flex justify-center px-4'>
				<Show when={notice()} keyed>
					{current => (
						<div
							class='border-field bg-overlay motion-safe:animate-folio-notice pointer-events-auto flex max-w-120 items-center gap-3 rounded-lg border py-1.5 pr-2 pl-3 shadow-lg'
							onMouseEnter={() => setHeld(true)}
							onMouseLeave={() => setHeld(false)}
							onFocusIn={() => setHeld(true)}
							onFocusOut={() => setHeld(false)}
						>
							<span class='text-fg min-w-0 truncate text-[13px]'>{current.text}</span>
							<Show when={current.undo}>
								<button
									type='button'
									class='border-line text-fg hover:bg-dim h-7 shrink-0 border px-2 text-[12px]'
									onClick={() => {
										close()
										current.undo?.()
									}}
								>
									{content.undo.value}
								</button>
							</Show>
							<button
								type='button'
								aria-label={content.close.value}
								class='text-muted hover:text-fg flex size-6 shrink-0 items-center justify-center'
								onClick={close}
							>
								<Icon svg={X} class='size-3.5' />
							</button>
						</div>
					)}
				</Show>
			</div>
		</NoticeContext>
	)
}

export { NOTICE_MS, NoticeProvider, useNotify }
