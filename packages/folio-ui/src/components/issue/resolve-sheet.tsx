import { useRef, useState } from 'react'
import { Button } from '@thom/folio-ui/components/ui/button'
import { Input } from '@journ/bloom/input'
import { Sheet } from '@thom/folio-ui/components/ui/sheet'
import { Toast } from '@journ/bloom/toast'
import { useResolveIssue } from '@thom/folio-ui/app/use-resolve-issue'
import { controlClasses, FieldError, FieldLabel, Hint } from '@thom/folio-ui/components/issue/form-fields'
import { focusOnMount } from '@thom/folio-ui/components/ui/focus-on-mount'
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
	const [missingAnswer, setMissingAnswer] = useState(false)
	const [confirming, setConfirming] = useState(false)
	const [saving, setSaving] = useState<ResolveIssueInput['status']>()
	const answerField = useRef<HTMLInputElement>(null)

	const hasAnswer = () => {
		if (answer.trim() !== '') return true

		setMissingAnswer(true)
		answerField.current?.focus()
		return false
	}

	const submit = async (status: ResolveIssueInput['status']) => {
		if (!hasAnswer()) return

		setSaving(status)
		setError(undefined)
		const result = await resolveIssue(issue.projectId, issue.id, { answer: answer.trim(), detail, status })
		setSaving(undefined)
		setConfirming(false)

		if (!result.success) {
			setError(result.error.message)
			return
		}

		Toast.show.success(status === 'done' ? 'Answer recorded.' : 'Ruled out.')
		onResolved()
	}

	return (
		<form
			noValidate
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
						ref={answerField}
						id='resolve-answer'
						type='text'
						value={answer}
						onChange={event => {
							setAnswer(event.target.value)
							setMissingAnswer(false)
						}}
						autoComplete='off'
						autoFocus
						required
						aria-invalid={missingAnswer || error ? true : undefined}
						aria-describedby={missingAnswer ? 'resolve-answer-error' : undefined}
					/>
					{missingAnswer && <FieldError id='resolve-answer-error'>Write the answer first.</FieldError>}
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

			{confirming ? (
				<div className='space-y-2'>
					<p className='text-sm'>Cancel this ticket? It cannot be reopened.</p>
					<div className='flex gap-2'>
						<Button
							ref={focusOnMount}
							type='button'
							tone='outline'
							className='flex-1'
							disabled={saving !== undefined}
							onClick={() => setConfirming(false)}
						>
							Keep
						</Button>
						<Button
							type='button'
							tone='coral'
							className='flex-1'
							pending={saving === 'cancelled'}
							onClick={() => void submit('cancelled')}
						>
							Rule out
						</Button>
					</div>
				</div>
			) : (
				<div className='space-y-2'>
					<Button type='submit' className='w-full' pending={saving === 'done'} disabled={saving !== undefined}>
						Resolve
					</Button>
					<Button
						type='button'
						tone='ghost'
						className='w-full'
						disabled={saving !== undefined}
						onClick={() => {
							if (hasAnswer()) setConfirming(true)
						}}
					>
						Rule out of scope
					</Button>
					<Hint>Ruling out cancels the ticket, and the answer says why. A cancelled ticket cannot be reopened.</Hint>
				</div>
			)}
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
