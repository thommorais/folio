import { For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { Modal } from '_/components/ui/modal'
import { Keycap } from '_/components/ui/keycap'

type Shortcut = {
	readonly label: string
	readonly keys: readonly string[]
}

const ShortcutSheet = (props: { readonly open: boolean; readonly onClose: () => void }) => {
	const content = useIntlayer('shortcuts')

	const go = (): readonly Shortcut[] => [
		{ label: content.palette.value, keys: ['⌘', 'K'] },
		{ label: content.inbox.value, keys: ['g', 'i'] },
		{ label: content.tickets.value, keys: ['g', 't'] },
		{ label: content.docs.value, keys: ['g', 'd'] },
		{ label: content.plans.value, keys: ['g', 'p'] },
		{ label: content.activity.value, keys: ['g', 'a'] },
		{ label: content.home.value, keys: ['g', 'h'] },
	]
	const lists = (): readonly Shortcut[] => [
		{ label: content.move.value, keys: ['j', 'k'] },
		{ label: content.fold.value, keys: ['←', '→'] },
		{ label: content.up.value, keys: ['←'] },
		{ label: content.note.value, keys: ['n'] },
		{ label: content.resize.value, keys: ['←', '→'] },
		{ label: content.resetWidth.value, keys: ['dblclick'] },
	]
	const writing = (): readonly Shortcut[] => [
		{ label: content.submit.value, keys: ['↵'] },
		{ label: content.cancel.value, keys: ['esc'] },
		{ label: content.openSheet.value, keys: ['?'] },
	]

	const Column = (props: { readonly title: string; readonly shortcuts: readonly Shortcut[] }) => (
		<section class='flex flex-col gap-2'>
			<h2 class='text-muted text-[11px]'>{props.title}</h2>
			<ul class='flex flex-col gap-1'>
				<For each={props.shortcuts}>
					{shortcut => (
						<li class='flex items-center gap-3'>
							<span class='text-fg min-w-0 flex-1 truncate text-[13px]'>{shortcut.label}</span>
							<span class='flex shrink-0 items-center gap-1'>
								<For each={shortcut.keys}>{key => <Keycap>{key}</Keycap>}</For>
							</span>
						</li>
					)}
				</For>
			</ul>
		</section>
	)

	return (
		<Show when={props.open}>
			<Modal
				label={content.title.value}
				onClose={props.onClose}
				class='mx-auto mt-24 max-h-[calc(100%-8rem)] w-220 max-w-[92vw] gap-5 overflow-y-auto border p-5'
			>
				<div class='flex items-center gap-2'>
					<h1 class='text-strong flex-1 text-[17px] font-medium'>{content.title.value}</h1>
					<button
						type='button'
						autofocus
						class='text-muted hover:text-fg -mr-1.5 inline-flex h-7 items-center gap-1.5 px-1.5 text-[12px]'
						onClick={() => props.onClose()}
					>
						{content.close.value}
						<Keycap>esc</Keycap>
					</button>
				</div>
				<div class='grid grid-cols-1 gap-8 md:grid-cols-3'>
					<Column title={content.go.value} shortcuts={go()} />
					<Column title={content.lists.value} shortcuts={lists()} />
					<Column title={content.writing.value} shortcuts={writing()} />
				</div>
			</Modal>
		</Show>
	)
}

export { ShortcutSheet }
