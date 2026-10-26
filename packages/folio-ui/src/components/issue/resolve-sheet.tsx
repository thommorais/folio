import { useState } from 'react'
import { Button } from '@thom/folio-ui/components/ui/button'
import { Input } from '@journ/bloom/input'
import { Sheet } from '@thom/folio-ui/components/ui/sheet'
import { Toast } from '@journ/bloom/toast'
import { useResolveIssue } from '@thom/folio-ui/app/use-resolve-issue'
import { controlClasses, FieldLabel, Hint } from '@thom/folio-ui/components/issue/form-fields'
import type { Issue } from '@thom/folio-domain/core/domain/issue'
import type { ResolveIssueInput } from '@thom/folio-domain/core/ports/issues'

type FormProps = {
	readonly issue: Issue
	readonly onResolved: () => void
}

const ResolveForm = ({ issue, onResolved }: FormProps) => {
	const resolveIssue = useResolveIssue()
	const [answer, setAnswer] = useState('')
	const [detail, setDetail] = useState('')
	const [error, setError] = useState<string>()
	const [saving, setSaving] = useState<ResolveIssueInput['status']>()

	const submit = async (status: ResolveIssueInput['status']) => {
		if (answer.trim() === '') return

		setSaving(status)
		setError(undefined)
		const result = await resolveIssue(issue.projectId, issue.id, { answer: answer.trim(), detail, status })
		setSaving(undefined)

		if (!result.success) {
			setError(result.error.message)
			return
		}

		Toast.show.success(status === 'done' ? 'Answer recorded.' : 'Ruled out.')
		onResolved()
	}

	return (
		<form
			onSubmit={event => {
				event.preventDefault()
				void submit('done')
			}}
			className='flex h-full flex-col gap-8'
		>
			<Sheet.Header>
				<h2 className='font-serif text-lg'>Record the answer</h2>
			</Sheet.Header>

			<div className='min-h-0 flex-1 space-y-8 overflow-y-auto'>
				<div className='space-y-2'>
					<FieldLabel htmlFor='resolve-answer'>Answer</FieldLabel>
					<Input
						id='resolve-answer'
						type='text'
						value={answer}
						onChange={event => setAnswer(event.target.value)}
						autoComplete='off'
						autoFocus
						required
						aria-invalid={error ? true : undefined}
					/>
					<Hint>One line. A map lists it next to the ticket title.</Hint>
				</div>

				<div className='space-y-2'>
					<FieldLabel htmlFor='resolve-detail'>Reasoning</FieldLabel>
					<textarea
						id='resolve-detail'
						value={detail}
						onChange={event => setDetail(event.target.value)}
						rows={8}
						className={`${controlClasses} block resize-none py-2`}
					/>
					<Hint>Optional. Markdown. Kept as a resolution entry linked from the ticket.</Hint>
				</div>

				{error && <p className='text-destructive text-sm'>{error}</p>}
			</div>

			<div className='space-y-2'>
				<Button
					type='submit'
					className='w-full'
					pending={saving === 'done'}
					disabled={answer.trim() === '' || saving !== undefined}
				>
					Resolve
				</Button>
				<Button
					type='button'
					tone='ghost'
					className='w-full'
					pending={saving === 'cancelled'}
					disabled={answer.trim() === '' || saving !== undefined}
					onClick={() => void submit('cancelled')}
				>
					Rule out of scope
				</Button>
				<Hint>Ruling out cancels the ticket, and the answer says why. A cancelled ticket cannot be reopened.</Hint>
			</div>
		</form>
	)
}

type Props = {
	readonly issue: Issue
	readonly open: boolean
	readonly onOpenChange: (open: boolean) => void
}

const ResolveSheet = ({ issue, open, onOpenChange }: Props) => (
	<Sheet.Root open={open} onOpenChange={onOpenChange}>
		<Sheet.Content title='Resolve'>
			{open && <ResolveForm issue={issue} onResolved={() => onOpenChange(false)} />}
		</Sheet.Content>
	</Sheet.Root>
)

export { ResolveSheet }
