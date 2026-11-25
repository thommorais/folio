import { Plus } from 'lucide-react'
import { useRef, useState } from 'react'
import { Button } from '@thom/folio-ui/components/ui/button'
import { Input } from '@journ/bloom/input'
import { Sheet } from '@thom/folio-ui/components/ui/sheet'
import { Toast } from '@journ/bloom/toast'
import { useCreateIssue } from '@thom/folio-ui/app/use-create-issue'
import { controlClasses, FieldError, FieldLabel, Hint } from '@thom/folio-ui/components/issue/form-fields'
import { useProjectRef } from '@thom/folio-ui/routing/use-project-ref'
import { ISSUE_KIND, PRIORITIES, PRIORITY, SIZES, isSize, type Priority } from '@thom/folio-domain/core/domain/issue'

const CreateTicketForm = ({ project, onCreated }: { readonly project: string; readonly onCreated: () => void }) => {
	const createIssue = useCreateIssue()
	const ref = useProjectRef(project)
	const [title, setTitle] = useState('')
	const [body, setBody] = useState('')
	const [priority, setPriority] = useState<Priority>(PRIORITY.MEDIUM)
	const [size, setSize] = useState('')
	const [error, setError] = useState<string>()
	const [missingTitle, setMissingTitle] = useState(false)
	const titleField = useRef<HTMLInputElement>(null)
	const [creating, setCreating] = useState(false)

	const onSubmit = async (event: React.FormEvent<HTMLFormElement>) => {
		event.preventDefault()
		if (title.trim() === '') {
			setMissingTitle(true)
			titleField.current?.focus()
			return
		}

		const points = Number(size)

		setCreating(true)
		setError(undefined)
		const result = await createIssue(ref, {
			kind: ISSUE_KIND.TICKET,
			title: title.trim(),
			body: body.trim() === '' ? undefined : body,
			priority,
			size: isSize(points) ? points : undefined,
		})
		setCreating(false)

		if (!result.success) {
			setError(result.error.message)
			return
		}

		Toast.show.success(`Created ${result.value.slug}.`)
		onCreated()
	}

	return (
		<form onSubmit={onSubmit} noValidate className='flex h-full flex-col gap-8'>
			<Sheet.Header>
				<h2 className='font-serif text-lg'>Create ticket</h2>
			</Sheet.Header>

			<div className='min-h-0 flex-1 space-y-8 overflow-y-auto'>
				<div className='space-y-2'>
					<FieldLabel htmlFor='ticket-title'>Title</FieldLabel>
					<Input
						ref={titleField}
						id='ticket-title'
						type='text'
						value={title}
						onChange={event => {
							setTitle(event.target.value)
							setMissingTitle(false)
						}}
						placeholder='What needs doing?'
						autoComplete='off'
						autoFocus
						required
						aria-invalid={missingTitle || error ? true : undefined}
						aria-describedby={missingTitle ? 'ticket-title-error' : undefined}
					/>
					{missingTitle && <FieldError id='ticket-title-error'>Add a title.</FieldError>}
					<Hint>The slug is derived from it.</Hint>
				</div>

				<div className='space-y-2'>
					<FieldLabel htmlFor='ticket-body'>Description</FieldLabel>
					<textarea
						id='ticket-body'
						value={body}
						onChange={event => setBody(event.target.value)}
						rows={8}
						className={`${controlClasses} block resize-none py-2`}
					/>
					<Hint>Markdown.</Hint>
				</div>

				<div className='flex gap-4'>
					<div className='flex-1 space-y-2'>
						<FieldLabel htmlFor='ticket-priority'>Priority</FieldLabel>
						<select
							id='ticket-priority'
							value={priority}
							onChange={event => setPriority(event.target.value as Priority)}
							className={`${controlClasses} h-9`}
						>
							{PRIORITIES.map(value => (
								<option key={value} value={value}>
									{value}
								</option>
							))}
						</select>
					</div>

					<div className='flex-1 space-y-2'>
						<FieldLabel htmlFor='ticket-size'>Size</FieldLabel>
						<select
							id='ticket-size'
							value={size}
							onChange={event => setSize(event.target.value)}
							className={`${controlClasses} h-9`}
						>
							<option value=''>Unsized</option>
							{SIZES.map(value => (
								<option key={value} value={value}>
									{value}
								</option>
							))}
						</select>
					</div>
				</div>

				{error && <p className='text-destructive text-sm'>{error}</p>}
			</div>

			<Button type='submit' className='w-full' pending={creating}>
				Create
			</Button>
		</form>
	)
}

const CreateTicketSheet = ({ project }: { readonly project: string }) => {
	const [open, setOpen] = useState(false)

	return (
		<Sheet.Root open={open} onOpenChange={setOpen}>
			<Sheet.Trigger asChild>
				<Button tone='outline' size='icon' aria-label='Create ticket'>
					<Plus data-slot='icon' />
				</Button>
			</Sheet.Trigger>
			<Sheet.Content title='Create ticket'>
				{open && <CreateTicketForm project={project} onCreated={() => setOpen(false)} />}
			</Sheet.Content>
		</Sheet.Root>
	)
}

export { CreateTicketSheet }
