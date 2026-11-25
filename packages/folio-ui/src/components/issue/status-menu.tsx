import { Check, ChevronDown } from 'lucide-react'
import { useState } from 'react'
import { Button } from '@thom/folio-ui/components/ui/button'
import { focusOnMount } from '@thom/folio-ui/components/ui/focus-on-mount'
import { DropdownMenu } from '@journ/bloom/dropdown-menu'
import { Toast } from '@journ/bloom/toast'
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
	const [applying, setApplying] = useState<IssueStatus>()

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
		setApplying(status)
		const result = await setStatus(issue.id, status)
		setSaving(false)
		setApplying(undefined)

		if (!result.success) {
			Toast.show.error(result.error.message)
			return
		}

		setOpen(false)
		setPending(undefined)
	}

	return (
		<DropdownMenu.Root open={open} onOpenChange={onOpenChange}>
			<DropdownMenu.Trigger asChild>
				<Button tone='ghost' size='sm' className='text-dim -ml-2 gap-1.5' aria-label='Change status'>
					{label}
					<ChevronDown data-slot='icon' />
				</Button>
			</DropdownMenu.Trigger>

			<DropdownMenu.Content align='start'>
				{pending === undefined ? (
					choices.map(choice => (
						<DropdownMenu.Item
							key={choice.status}
							className='gap-2'
							disabled={choice.disabled !== undefined || (applying !== undefined && applying !== choice.status)}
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
						</DropdownMenu.Item>
					))
				) : (
					<>
						<DropdownMenu.Label className='max-w-64 text-sm font-normal'>
							Cancel this issue? It cannot be reopened.
						</DropdownMenu.Label>
						<DropdownMenu.Item
							ref={focusOnMount}
							disabled={saving}
							onSelect={event => {
								event.preventDefault()
								setPending(undefined)
							}}
						>
							Keep
						</DropdownMenu.Item>
						<DropdownMenu.Item
							className='text-destructive'
							disabled={saving}
							onSelect={event => {
								event.preventDefault()
								void apply(pending)
							}}
						>
							{saving ? 'Cancelling…' : 'Cancel issue'}
						</DropdownMenu.Item>
					</>
				)}
			</DropdownMenu.Content>
		</DropdownMenu.Root>
	)
}

export { StatusMenu }
