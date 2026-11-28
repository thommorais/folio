import { useRef, useState } from 'react'
import { Button } from '@thom/folio-ui/components/ui/button'
import { Input } from '@journ/bloom/input'
import { Sheet } from '@thom/folio-ui/components/ui/sheet'
import { Toast } from '@journ/bloom/toast'
import { useUpdateIssue } from '@thom/folio-ui/app/use-update-issue'
import { controlClasses, FieldError, FieldLabel, Hint } from '@thom/folio-ui/components/issue/form-fields'
import { PRIORITIES, SIZES, isSize, type Issue, type Priority } from '@thom/folio-domain/core/domain/issue'

type FormProps = {
	readonly issue: Issue
	readonly onSaved: () => void
}

const EditIssueForm = ({ issue, onSaved }: FormProps) => {
	const updateIssue = useUpdateIssue()
	const [title, setTitle] = useState(issue.title)
	const [body, setBody] = useState(issue.body)
	const [priority, setPriority] = useState<Priority>(issue.priority)
	const [size, setSize] = useState(issue.size === undefined ? '' : String(issue.size))
	const [error, setError] = useState<string>()
	const [missingTitle, setMissingTitle] = useState(false)
	const titleField = useRef<HTMLInputElement>(null)
	const [saving, setSaving] = useState(false)

	const onSubmit = async (event: React.FormEvent<HTMLFormElement>) => {
		event.preventDefault()
		if (title.trim() === '') {
			setMissingTitle(true)
			titleField.current?.focus()
			return
		}

		const points = Number(size)

		setSaving(true)
		setError(undefined)
		const result = await updateIssue(issue.id, {
			title: title.trim(),
			body,
			priority,
			size: isSize(points) ? points : null,
		})
		setSaving(false)

		if (!result.success) {
			setError(result.error.message)
			return
		}

		Toast.show.success('Saved.')
		onSaved()
	}

	return (
		<form onSubmit={onSubmit} noValidate className='flex h-full flex-col gap-8'>
			<Sheet.Header>
				<h2 className='font-serif text-lg'>Edit ticket</h2>
			</Sheet.Header>

			<div className='min-h-0 flex-1 space-y-8 overflow-y-auto'>
				<div className='space-y-2'>
					<FieldLabel htmlFor='issue-title'>Title</FieldLabel>
					<Input
						ref={titleField}
						id='issue-title'
						type='text'
						value={title}
						onChange={event => {
							setTitle(event.target.value)
							setMissingTitle(false)
						}}
						autoComplete='off'
						autoFocus
						required
						aria-invalid={missingTitle || error ? true : undefined}
						aria-describedby={missingTitle ? 'issue-title-error' : undefined}
					/>
					{missingTitle && <FieldError id='issue-title-error'>Add a title.</FieldError>}
					<Hint>The slug stays {issue.slug}.</Hint>
				</div>

				<div className='space-y-2'>
					<FieldLabel htmlFor='issue-body'>Description</FieldLabel>
					<textarea
						id='issue-body'
						value={body}
						onChange={event => setBody(event.target.value)}
						rows={8}
						className={`${controlClasses} block resize-none py-2`}
					/>
					<Hint>Markdown.</Hint>
				</div>

				<div className='flex gap-4'>
					<div className='flex-1 space-y-2'>
						<FieldLabel htmlFor='issue-priority'>Priority</FieldLabel>
						<select
							id='issue-priority'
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
						<FieldLabel htmlFor='issue-size'>Size</FieldLabel>
						<select
							id='issue-size'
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

			<Button type='submit' className='w-full' pending={saving}>
				Save
			</Button>
		</form>
	)
}

type Props = {
	readonly issue: Issue
	readonly open: boolean
	readonly onOpenChange: (open: boolean) => void
}

const EditIssueSheet = ({ issue, open, onOpenChange }: Props) => (
	<Sheet.Root open={open} onOpenChange={onOpenChange}>
		<Sheet.Content title='Edit'>
			{open && <EditIssueForm issue={issue} onSaved={() => onOpenChange(false)} />}
		</Sheet.Content>
	</Sheet.Root>
)

export { EditIssueSheet }
