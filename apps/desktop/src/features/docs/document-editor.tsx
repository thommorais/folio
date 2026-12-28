import { type Entry, entryHeadline } from '@thom/desktop-core/domain/entry'
import { createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { docPath } from '_/app/route-paths'
import { CaretRight as ChevronRight } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import type { useDocumentEditor } from './use-document-editor'

const DocumentEditor = (props: { project: string; entry: Entry; editor: ReturnType<typeof useDocumentEditor> }) => {
	const content = useIntlayer('docs')
	const { draft, setDraft, cancel, save, saving, saveError } = props.editor
	const [slashOpen, setSlashOpen] = createSignal(false)
	let editor: HTMLTextAreaElement | undefined
	const wrap = (before: string, after = '') => {
		if (editor === undefined) return
		const start = editor.selectionStart
		const end = editor.selectionEnd
		const value = draft()
		const next = `${value.slice(0, start)}${before}${value.slice(start, end)}${after}${value.slice(end)}`
		setDraft(next)
		queueMicrotask(() => {
			editor?.focus()
			editor?.setSelectionRange(start + before.length, end + before.length)
		})
	}
	const prefix = (marker: string) => {
		if (editor === undefined) return
		const start = editor.selectionStart
		const value = draft()
		const lineStart = value.lastIndexOf('\n', start - 1) + 1
		const next = `${value.slice(0, lineStart)}${marker}${value.slice(lineStart)}`
		setDraft(next)
		queueMicrotask(() => {
			editor?.focus()
			editor?.setSelectionRange(start + marker.length, start + marker.length)
		})
	}
	const insertBlock = (snippet: string) => {
		const value = draft()
		const next = value.endsWith('/') ? `${value.slice(0, -1)}${snippet}` : `${value}${snippet}`
		setDraft(next)
		setSlashOpen(false)
		queueMicrotask(() => editor?.focus())
	}
	return (
		<div class='h-full overflow-y-auto'>
			<div class='border-line flex h-11 items-center gap-2 border-b pr-3 pl-[calc(var(--shell-inset,0px)+1.5rem)]'>
				<a href={docPath(props.project)} class='text-muted hover:text-fg text-[13px]'>
					{content.backToDocs.value}
				</a>
				<Icon svg={ChevronRight} class='text-faint size-3' />
				<span class='text-fg truncate text-[13px]'>{props.entry.title || entryHeadline(props.entry)}</span>
				<span class='flex-1' />
				<button
					type='button'
					class='text-muted hover:text-fg h-7 px-2 text-[13px]'
					disabled={saving()}
					onClick={cancel}
				>
					{content.cancel.value}
				</button>
				<button
					type='button'
					class='folio-primary inline-flex h-7 items-center px-2.5 text-[13px] hover:opacity-90 disabled:opacity-50'
					disabled={saving()}
					onClick={() => save(props.entry)}
				>
					{saving() ? content.saving.value : content.save.value}
				</button>
			</div>
			<fieldset
				disabled={saving()}
				class='mx-auto flex w-full max-w-200 flex-col gap-3 px-[max(1.5rem,var(--shell-inset,0px))] py-6'
			>
				<h1 class='text-strong text-[26px]/8 font-semibold'>{props.entry.title || entryHeadline(props.entry)}</h1>
				<div
					class='border-line flex flex-wrap items-center gap-0.5 border px-1 py-1'
					role='toolbar'
					aria-label={content.toolbar.value}
				>
					<For
						each={[
							{ label: content.heading.value, action: () => prefix('## ') },
							{ label: content.bold.value, action: () => wrap('**', '**') },
							{ label: content.italic.value, action: () => wrap('*', '*') },
							{ label: content.code.value, action: () => wrap('`', '`') },
							{ label: content.link.value, action: () => wrap('[', '](url)') },
							{ label: content.bulletList.value, action: () => prefix('- ') },
							{ label: content.numberedList.value, action: () => prefix('1. ') },
							{ label: content.quote.value, action: () => prefix('> ') },
						]}
					>
						{item => (
							<button
								type='button'
								aria-label={item.label}
								class='text-muted hover:text-fg hover:bg-dim h-6 px-1.5 font-mono text-[11px]'
								onClick={() => item.action()}
							>
								{item.label}
							</button>
						)}
					</For>
					<span class='text-faint ps-2 font-mono text-[10px]'>{content.slashHint.value}</span>
				</div>
				<div class='relative flex flex-col gap-1'>
					<textarea
						ref={element => {
							editor = element
						}}
						aria-label={content.editorLabel.value}
						class='border-field text-fg min-h-120 w-full resize-y border bg-transparent p-3 font-mono text-[13px]/6 select-text'
						value={draft()}
						onInput={event => {
							const value = event.currentTarget.value
							setDraft(value)
							const lineStart = value.lastIndexOf('\n') + 1
							setSlashOpen(value.slice(lineStart) === '/')
						}}
						onKeyDown={event => {
							if (event.key === 'Escape' && slashOpen()) {
								event.preventDefault()
								setSlashOpen(false)
							}
						}}
					/>
					<Show when={slashOpen()}>
						<div
							role='menu'
							aria-label={content.insertBlock.value}
							class='border-field bg-overlay absolute bottom-2 left-2 flex w-64 flex-col rounded-lg border shadow-lg'
						>
							<For
								each={[
									{ label: content.codeBlock.value, snippet: '```\n\n```' },
									{ label: content.callout.value, snippet: '> [!NOTE]\n> ' },
									{ label: content.table.value, snippet: '| | |\n| --- | --- |\n| | |' },
									{ label: content.divider.value, snippet: '\n---\n' },
								]}
							>
								{item => (
									<button
										type='button'
										role='menuitem'
										class='text-fg hover:bg-dim px-2 py-1.5 text-left text-[13px]'
										onClick={() => insertBlock(item.snippet)}
									>
										{item.label}
									</button>
								)}
							</For>
						</div>
					</Show>
				</div>
				<Show when={saveError()}>
					<p role='alert' class='text-red text-xs'>
						{content.saveFailed.value}
					</p>
				</Show>
			</fieldset>
		</div>
	)
}
export { DocumentEditor }
