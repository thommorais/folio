import { Input } from '@journ/bloom/input'
import { Toast } from '@journ/bloom/toast'
import { useRef, useState } from 'react'
import { useContainer } from '@thom/folio-ui/app/container'
import { controlClasses, FieldError, FieldLabel, Hint } from '@thom/folio-ui/components/issue/form-fields'
import { Button } from '@thom/folio-ui/components/ui/button'
import {
	applyDecisionForm,
	type Decision,
	type DecisionForm,
	decisionForm,
} from '@thom/folio-domain/core/domain/decision'

type FormProps = {
	readonly decision: Decision
	readonly project: string
	readonly onDone: () => void
}

type TextAreaProps = {
	readonly id: keyof DecisionForm
	readonly label: string
	readonly hint: string
	readonly rows: number
	readonly form: DecisionForm
	readonly onChange: (field: keyof DecisionForm, value: string) => void
}

const TextArea = ({ id, label, hint, rows, form, onChange }: TextAreaProps) => (
	<div className='space-y-2'>
		<FieldLabel htmlFor={`decision-${id}`}>{label}</FieldLabel>
		<textarea
			id={`decision-${id}`}
			value={form[id]}
			onChange={event => onChange(id, event.target.value)}
			rows={rows}
			className={`${controlClasses} block resize-y py-2`}
		/>
		<Hint>{hint}</Hint>
	</div>
)

const ReviseForm = ({ decision, project, onDone }: FormProps) => {
	const { decisions } = useContainer()
	const [form, setForm] = useState<DecisionForm>(() => decisionForm(decision.content))
	const [error, setError] = useState<string>()
	const [saving, setSaving] = useState(false)
	const [missing, setMissing] = useState<'title' | 'outcome'>()
	const titleField = useRef<HTMLInputElement>(null)
	const outcomeField = useRef<HTMLInputElement>(null)
	const { options } = decision.content
	const change = (field: keyof DecisionForm, value: string) => {
		setForm(current => ({ ...current, [field]: value }))
		if (field === missing) setMissing(undefined)
	}
	const area = { form, onChange: change }

	const submit = async () => {
		if (form.title.trim() === '') {
			setMissing('title')
			titleField.current?.focus()
			return
		}

		if (form.chosen === '' && form.outcome.trim() === '') {
			setMissing('outcome')
			outcomeField.current?.focus()
			return
		}

		setSaving(true)
		setError(undefined)
		const result = await decisions.revise(project, decision.number, applyDecisionForm(decision.content, form))
		setSaving(false)
		if (!result.success) {
			setError(result.error.message)
			return
		}
		Toast.show.success(`${decision.ref} saved as version ${result.value.version}.`)
		onDone()
	}

	return (
		<form
			noValidate
			onSubmit={event => {
				event.preventDefault()
				void submit()
			}}
			className='flex h-full flex-col gap-8'
		>
			<header className='space-y-1'>
				<p className='text-dimmer font-mono text-xs'>{decision.ref}</p>
				<h2 className='font-serif text-2xl'>Revise</h2>
			</header>

			<div className='min-h-0 flex-1 space-y-8 overflow-y-auto'>
				<div className='space-y-2'>
					<FieldLabel htmlFor='decision-title'>Title</FieldLabel>
					<Input
						ref={titleField}
						id='decision-title'
						type='text'
						value={form.title}
						onChange={event => change('title', event.target.value)}
						autoComplete='off'
						required
						aria-invalid={missing === 'title' ? true : undefined}
						aria-describedby={missing === 'title' ? 'decision-title-error' : undefined}
					/>
					{missing === 'title' && <FieldError id='decision-title-error'>Add a title.</FieldError>}
				</div>

				<TextArea id='context' label='Context and problem statement' hint='Markdown.' rows={6} {...area} />
				<TextArea id='drivers' label='Decision drivers' hint='One per line.' rows={3} {...area} />

				{options.length > 0 && (
					<div className='space-y-2'>
						<FieldLabel htmlFor='decision-chosen'>Chosen option</FieldLabel>
						<select
							id='decision-chosen'
							value={form.chosen}
							onChange={event => change('chosen', event.target.value)}
							className={`${controlClasses} h-9`}
						>
							{options.map(option => (
								<option key={option.key} value={option.key}>
									{option.text}
								</option>
							))}
							<option value=''>None of these, write the outcome</option>
						</select>
						<Hint>The outcome is the text of the chosen option.</Hint>
					</div>
				)}

				{form.chosen === '' && (
					<div className='space-y-2'>
						<FieldLabel htmlFor='decision-outcome'>Outcome</FieldLabel>
						<Input
							ref={outcomeField}
							id='decision-outcome'
							type='text'
							value={form.outcome}
							onChange={event => change('outcome', event.target.value)}
							autoComplete='off'
							required
							aria-invalid={missing === 'outcome' ? true : undefined}
							aria-describedby={missing === 'outcome' ? 'decision-outcome-error' : undefined}
						/>
						{missing === 'outcome' && <FieldError id='decision-outcome-error'>Write the outcome.</FieldError>}
					</div>
				)}

				<TextArea
					id='why'
					label='Reason'
					hint='Full sentences, shown under the outcome as written. Leave it empty if you do not know yet.'
					rows={3}
					{...area}
				/>
				<TextArea id='positive' label='Good consequences' hint='One per line.' rows={3} {...area} />
				<TextArea id='negative' label='Bad consequences' hint='One per line.' rows={3} {...area} />
				<TextArea id='links' label='Links' hint='One URL per line.' rows={2} {...area} />

				{error && <p className='text-destructive text-sm'>{error}</p>}
			</div>

			<div className='space-y-2'>
				<div className='flex gap-2'>
					<Button type='button' tone='outline' className='flex-1' disabled={saving} onClick={onDone}>
						Cancel
					</Button>
					<Button type='submit' className='flex-1' pending={saving} disabled={saving}>
						Save as version {decision.version + 1}
					</Button>
				</div>
				<Hint>A proposed decision keeps every version. It cannot change after you accept it.</Hint>
			</div>
		</form>
	)
}

export { ReviseForm }
