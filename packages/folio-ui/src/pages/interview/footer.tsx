import { useState } from 'react'
import { Button } from '@thom/folio-ui/components/ui/button'
import { summarize, type StagedMap } from '@thom/folio-domain/core/domain/interview'

type Props = {
	readonly staged: StagedMap
	readonly count: number
	readonly canSend: boolean
	readonly canFinish: boolean
	readonly sending: boolean
	readonly pending: boolean
	readonly working: boolean
	readonly locked: boolean
	readonly error: string | undefined
	readonly onSend: (finish: boolean) => void
}

const FINISH_BLOCKED = 'Answer or defer every open question first.'

const status = ({ count, staged, pending, working, locked, error }: Props, finishBlocked: boolean): string => {
	if (locked) return 'This interview is finished.'
	if (error) return error
	if (finishBlocked) return FINISH_BLOCKED
	if (pending) return 'Sent. Tell the agent to continue.'
	if (working) return 'The agent is working. Send unlocks when it is waiting.'

	return count === 0 ? 'Nothing staged. Pick an option or write in the discussion.' : `Staged: ${summarize(staged)}.`
}

const Footer = (props: Props) => {
	const { canSend, canFinish, sending, count, onSend, error } = props
	const [confirming, setConfirming] = useState(false)
	const [finishBlocked, setFinishBlocked] = useState(false)
	const blocked = finishBlocked && !canFinish

	return (
		<footer className='border-border bg-background sticky bottom-0 flex items-center justify-between gap-4 border-t py-4'>
			<p className={error || blocked ? 'text-destructive text-sm' : 'text-dim text-sm'} role='status'>
				{status(props, blocked)}
			</p>

			<div className='flex items-center gap-2'>
				{confirming ? (
					<>
						<span className='text-dim text-sm'>Close the interview after this Send?</span>
						<Button
							size='sm'
							pending={sending}
							disabled={!canSend}
							onClick={() => {
								setConfirming(false)
								onSend(true)
							}}
						>
							Finish
						</Button>
						<Button size='sm' tone='ghost' onClick={() => setConfirming(false)}>
							Cancel
						</Button>
					</>
				) : (
					<>
						<Button
							size='sm'
							tone='outline'
							disabled={props.locked}
							onClick={() => {
								if (canFinish) setConfirming(true)
								else setFinishBlocked(true)
							}}
						>
							Finish
						</Button>
						<Button size='sm' pending={sending} disabled={!canSend || count === 0} onClick={() => onSend(false)}>
							{count > 0 ? `Send ${count}` : 'Send'}
						</Button>
					</>
				)}
			</div>
		</footer>
	)
}

export { Footer }
