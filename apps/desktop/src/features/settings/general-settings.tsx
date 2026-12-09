import { createSignal, Show, untrack } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import type { Project } from '@thom/desktop-core/domain/project'
import type { JSX } from '@solidjs/web'
import { useProjectSettings } from './use-settings'

const Field = (props: { readonly label: string; readonly for: string; readonly children: JSX.Element }) => (
	<div class='grid grid-cols-[9rem_minmax(0,1fr)] items-start gap-4 py-2'>
		<label for={props.for} class='text-muted pt-1.5 text-[13px]'>
			{props.label}
		</label>
		{props.children}
	</div>
)

const GeneralSettings = (props: { project: Project }) => {
	const content = useIntlayer('settings')
	const [name, setName] = createSignal(untrack(() => props.project.name))
	const [description, setDescription] = createSignal(untrack(() => props.project.description))
	const operation = useProjectSettings()
	const save = () => operation.run({ project: props.project, name: name().trim(), description: description().trim() })
	return (
		<section aria-labelledby='settings-general'>
			<h2 id='settings-general' class='text-fg pb-2 text-[15px] font-medium'>
				{content.general.value}
			</h2>
			<Field label={content.name.value} for='settings-name'>
				<input
					id='settings-name'
					disabled={operation.pending()}
					value={name()}
					maxlength={120}
					spellcheck={false}
					class='border-line text-fg focus:border-fg h-8 w-full border bg-transparent px-2 text-[13px] outline-none'
					onInput={event => {
						setName(event.currentTarget.value)
						operation.reset()
					}}
				/>
			</Field>
			<Field label={content.slug.value} for='settings-slug'>
				<span
					id='settings-slug'
					class='text-muted border-line inline-flex h-8 items-center border px-2 font-mono text-[12px]'
				>
					{props.project.slug}
				</span>
			</Field>
			<Field label={content.description.value} for='settings-description'>
				<textarea
					id='settings-description'
					disabled={operation.pending()}
					value={description()}
					rows={2}
					class='border-line text-fg focus:border-fg w-full resize-y border bg-transparent p-2 text-[13px] outline-none'
					onInput={event => {
						setDescription(event.currentTarget.value)
						operation.reset()
					}}
				/>
			</Field>
			<Show when={operation.error()}>
				{failure => (
					<p role='alert' class='text-red pt-1 text-xs'>
						{content.errors[failure()].value}
					</p>
				)}
			</Show>
			<div class='flex items-center gap-2 pt-2'>
				<button
					type='button'
					class='bg-fg text-canvas inline-flex h-7.5 items-center px-2.5 text-[13px] hover:opacity-90 disabled:opacity-50'
					disabled={operation.pending()}
					onClick={save}
				>
					{operation.pending() ? content.saving.value : content.save.value}
				</button>
				<Show when={operation.done()}>
					<span role='status' class='text-muted font-mono text-[11px]'>
						{content.saved.value}
					</span>
				</Show>
			</div>
		</section>
	)
}
export { GeneralSettings }
