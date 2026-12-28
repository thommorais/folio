import type { WorkspaceError } from '@thom/desktop-core/ports/workspace'
import { createSignal, Show, untrack } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { FolderPlus } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { Button } from '_/components/ui/button'

type CreateWorkspaceProps = {
	readonly path: string
	readonly error?: WorkspaceError
	readonly pending: boolean
	readonly onCreate: (name: string) => void
	readonly current?: string
	readonly onBack: () => void
}

const folderName = (path: string): string =>
	path
		.replace(/[\\/]+$/, '')
		.split(/[\\/]/)
		.pop() ?? ''

const CreateWorkspace = (props: CreateWorkspaceProps) => {
	const content = useIntlayer('navigation')
	const [name, setName] = createSignal(untrack(() => folderName(props.path)))

	return (
		<main class='flex h-full flex-col'>
			<div data-tauri-drag-region class='h-9 shrink-0' />
			<form
				class='m-auto flex w-full max-w-sm flex-col gap-3 px-6 pb-16'
				onSubmit={event => {
					event.preventDefault()
					if (name().trim() !== '') props.onCreate(name().trim())
				}}
			>
				<Icon svg={FolderPlus} class='text-muted size-5' />
				<h1 class='text-strong text-lg font-medium'>{content.create.title.value}</h1>
				<p class='text-muted text-[13px]'>{content.create.description.value}</p>
				<dl class='flex flex-col gap-1'>
					<dt class='text-muted text-xs'>{content.create.folder.value}</dt>
					<dd class='text-fg truncate font-mono text-xs' title={props.path}>
						{props.path}
					</dd>
				</dl>
				<label class='text-muted text-xs' for='workspace-name'>
					{content.create.name.value}
				</label>
				<input
					id='workspace-name'
					value={name()}
					onInput={(event: InputEvent & { readonly currentTarget: HTMLInputElement }) =>
						setName(event.currentTarget.value)
					}
					spellcheck={false}
					autocomplete='off'
					class='border-field text-fg h-8 border bg-transparent px-2 text-xs select-text'
				/>
				<Show when={props.error}>
					{error => (
						<p role='alert' class='text-red text-xs'>
							{content.create.errors[error()].value}
						</p>
					)}
				</Show>
				<div class='flex items-center gap-2'>
					<Button tone='primary' type='submit' pending={props.pending} disabled={name().trim() === ''}>
						{content.create.submit.value}
					</Button>
					<Button tone='outline' type='button' disabled={props.pending} onClick={() => props.onBack()}>
						{props.current === undefined
							? content.create.other.value
							: content.create.backTo({ workspace: props.current }).value}
					</Button>
				</div>
			</form>
		</main>
	)
}

export { CreateWorkspace, folderName }
