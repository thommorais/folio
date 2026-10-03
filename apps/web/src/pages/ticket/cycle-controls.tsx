import { ArrowRight } from 'lucide-react'
import { useState } from 'react'
import { Button } from '@thom/ui/button'
import { toast } from '@thom/ui/toast'
import { useCycleActions } from '_/app/use-cycle-actions'
import { Why } from '_/components/why'
import type { Cycle, Phase } from '_/core/domain/cycle'
import { nextPhase } from '_/core/domain/cycle-actions'
import type { Result } from '_/lib/result'

const report = (result: Result<void>): boolean => {
	if (result.success) return true

	toast.error(result.error.message)
	return false
}

export const OpenCycleButton = ({ ticketId }: { readonly ticketId: string }) => {
	const { open } = useCycleActions()
	const [opening, setOpening] = useState(false)

	return (
		<Button
			variant='outline'
			size='sm'
			loading={opening}
			onClick={async () => {
				setOpening(true)
				report(await open(ticketId))
				setOpening(false)
			}}
		>
			Open cycle
		</Button>
	)
}

type AdvanceStep = {
	readonly phase: Phase
	readonly advancing: boolean
	readonly held: string | undefined
	readonly advance: () => Promise<void>
}

export const useAdvance = (cycle: Cycle, held: string | undefined): AdvanceStep | undefined => {
	const { advance } = useCycleActions()
	const [advancing, setAdvancing] = useState(false)
	const phase = nextPhase(cycle)

	if (phase === undefined) return undefined

	return {
		phase,
		advancing,
		held,
		advance: async () => {
			setAdvancing(true)
			report(await advance(cycle.id, phase))
			setAdvancing(false)
		},
	}
}

type ResolveProps = {
	readonly cycle: Cycle
	readonly onDone: () => void
}

export const ResolveForm = ({ cycle, onDone }: ResolveProps) => {
	const { resolve } = useCycleActions()
	const [text, setText] = useState('')
	const [busy, setBusy] = useState(false)

	return (
		<form
			className='border-border max-w-xl space-y-3 border p-4'
			onSubmit={async event => {
				event.preventDefault()
				setBusy(true)
				const done = report(await resolve(cycle.id, text.trim()))
				setBusy(false)
				if (done) onDone()
			}}
		>
			<div className='space-y-1'>
				<label htmlFor={`resolution-${cycle.id}`} className='block text-sm font-medium'>
					Resolve cycle {cycle.ordinal}
				</label>
				<p className='text-dim text-xs'>What happened this round. The cycle closes and the next one can open.</p>
			</div>
			<textarea
				id={`resolution-${cycle.id}`}
				value={text}
				onChange={event => setText(event.target.value)}
				rows={4}
				autoFocus
				className='border-border text-foreground focus-visible:border-ring block w-full resize-none border bg-transparent px-3 py-2 text-sm focus-visible:outline-none'
			/>
			<div className='flex justify-end gap-2'>
				<Button type='button' variant='ghost' size='sm' disabled={busy} onClick={onDone}>
					Cancel
				</Button>
				<Button type='submit' size='sm' loading={busy} disabled={text.trim() === ''}>
					Resolve
				</Button>
			</div>
		</form>
	)
}

export const AdvanceButton = ({ step }: { readonly step: AdvanceStep }) => (
	<Why reason={step.held}>
		<button
			type='button'
			onClick={() => void step.advance()}
			disabled={step.advancing || step.held !== undefined}
			title={step.held === undefined ? `Move to ${step.phase}` : undefined}
			aria-label={`Move to ${step.phase}`}
			className='border-border text-dim hover:border-foreground hover:text-foreground flex h-6 items-center gap-1 border border-dashed px-2 text-xs transition-colors disabled:pointer-events-none disabled:opacity-50'
		>
			{step.phase}
			<ArrowRight className='size-3' aria-hidden />
		</button>
	</Why>
)
