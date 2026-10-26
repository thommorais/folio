import { Check, ChevronDown } from 'lucide-react'
import { useState } from 'react'
import { Button } from '@thom/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@thom/ui/dropdown-menu'
import { toast } from '@thom/ui/toast'
import { useSetIssueStatus } from '@thom/folio-ui/app/use-set-issue-status'
import { StatusIcon } from '@thom/folio-ui/components/issue/status-icon'
import { ISSUE_STATUS, type Issue, type IssueStatus } from '@thom/folio-domain/core/domain/issue'
import { statusChoices } from '@thom/folio-domain/core/domain/status-choices'
import { ISSUE_STATUS_LABELS } from '@thom/folio-ui/components/issue/status-labels'

type Props = {
	readonly issue: Issue
	readonly openDecisions?: number
}

const StatusMenu = ({ issue, openDecisions }: Props) => {
	const setStatus = useSetIssueStatus()
	const [open, setOpen] = useState(false)
	const [pending, setPending] = useState<IssueStatus>()
	const [saving, setSaving] = useState(false)

	const label = (
		<>
			<StatusIcon status={issue.status} />
			{ISSUE_STATUS_LABELS[issue.status]}
		</>
	)

	const choices = statusChoices(issue, { openDecisions })
	if (issue.status === ISSUE_STATUS.CANCELLED) {
		return <span className='text-dim flex items-center gap-1.5 text-xs'>{label}</span>
	}

	const onOpenChange = (next: boolean) => {
		if (saving) return
		setOpen(next)
		if (!next) setPending(undefined)
	}

	const apply = async (status: IssueStatus) => {
		setSaving(true)
		const result = await setStatus(issue.id, status)
		setSaving(false)

		if (!result.success) {
			toast.error(result.error.message)
			return
		}

		setOpen(false)
		setPending(undefined)
	}

	return (
		<DropdownMenu open={open} onOpenChange={onOpenChange}>
			<DropdownMenuTrigger asChild>
				<Button variant='ghost' size='sm' className='text-dim -ml-2 gap-1.5' aria-label='Change status'>
					{label}
					<ChevronDown data-slot='icon' />
				</Button>
			</DropdownMenuTrigger>

			<DropdownMenuContent align='start'>
				{pending === undefined ? (
					choices.map(choice => (
						<DropdownMenuItem
							key={choice.status}
							className='gap-2'
							disabled={choice.disabled !== undefined}
							onSelect={event => {
								event.preventDefault()
								if (choice.current) return setOpen(false)
								if (choice.status === ISSUE_STATUS.CANCELLED) return setPending(choice.status)
								void apply(choice.status)
							}}
						>
							<StatusIcon status={choice.status} />
							<span className='flex min-w-0 flex-col'>
								{ISSUE_STATUS_LABELS[choice.status]}
								{choice.disabled !== undefined && (
									<span className='text-dimmer max-w-56 text-xs whitespace-normal'>{choice.disabled}</span>
								)}
							</span>
							{choice.current && <Check className='ml-auto size-4' />}
						</DropdownMenuItem>
					))
				) : (
					<div className='space-y-2 p-2'>
						<p className='text-sm'>Cancel this issue? It cannot be reopened.</p>
						<div className='flex justify-end gap-2'>
							<Button variant='ghost' size='sm' disabled={saving} onClick={() => setPending(undefined)}>
								Keep
							</Button>
							<Button variant='destructive' size='sm' loading={saving} onClick={() => void apply(pending)}>
								Cancel issue
							</Button>
						</div>
					</div>
				)}
			</DropdownMenuContent>
		</DropdownMenu>
	)
}

export { StatusMenu }
