import type { WorkspaceError } from '@thom/desktop-core/ports/workspace'
import { FolderOpen } from 'lucide-static'
import { createSignal, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { Icon } from '_/components/icon'
import { Button } from '_/components/ui/button'

type OpenWorkspaceProps = {
	readonly error?: WorkspaceError
	readonly pending: boolean
	readonly initialPath: string
	readonly onOpen: (path: string) => void
	readonly onChoose?: () => void
}

const OpenWorkspace = (props: OpenWorkspaceProps) => {
	const content = useIntlayer('navigation')
	const [path, setPath] = createSignal(props.initialPath)

	return (
		<main class='flex h-full flex-col'>
			<div data-tauri-drag-region class='h-9 shrink-0' />
			<form
				class='m-auto flex w-full max-w-sm flex-col gap-3 px-6 pb-16'
				onSubmit={event => {
					event.preventDefault()
					if (path().trim() !== '') props.onOpen(path().trim())
				}}
			>
				<Icon svg={FolderOpen} class='text-muted size-5' />
				<h1 class='text-fg text-lg font-medium'>{content.open.title.value}</h1>
				<p class='text-muted text-[13px]'>{content.open.description.value}</p>
				<label class='sr-only' for='workspace-path'>
					{content.open.path.value}
				</label>
				<input
					id='workspace-path'
					value={path()}
					onInput={(event: InputEvent & { readonly currentTarget: HTMLInputElement }) =>
						setPath(event.currentTarget.value)
					}
					spellcheck={false}
					autocomplete='off'
					class='border-line text-fg focus:border-fg h-8 border bg-transparent px-2 font-mono text-xs outline-none select-text'
				/>
				<Show when={props.error}>
					{error => (
						<p role='alert' class='text-red text-xs'>
							{content.open.errors[error()].value}
						</p>
					)}
				</Show>
				<div class='flex items-center gap-2'>
					<Button tone='primary' type='submit' pending={props.pending}>
						{content.open.submit.value}
					</Button>
					<Show when={props.onChoose}>
						{choose => (
							<Button tone='outline' type='button' disabled={props.pending} onClick={() => choose()()}>
								{content.open.choose.value}
							</Button>
						)}
					</Show>
				</div>
			</form>
		</main>
	)
}

export { OpenWorkspace }
