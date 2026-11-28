import { Archive, ArchiveRestore, Link2, MoreHorizontal, Pencil, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { Button } from '@thom/folio-ui/components/ui/button'
import { focusOnMount } from '@thom/folio-ui/components/ui/focus-on-mount'
import { DropdownMenu } from '@journ/bloom/dropdown-menu'
import { Toast } from '@journ/bloom/toast'
import { useArchiveIssue } from '@thom/folio-ui/app/use-archive-issue'
import { useDeleteIssue } from '@thom/folio-ui/app/use-delete-issue'
import { EditIssueSheet } from '@thom/folio-ui/components/issue/edit-issue-sheet'
import { ShareSheetPanel } from '@thom/folio-ui/components/share/share-sheet'
import type { Issue } from '@thom/folio-domain/core/domain/issue'
import type { ShareTarget } from '@thom/folio-domain/core/domain/share'

type Props = {
	readonly issue: Issue
	readonly onDeleted: () => void
	readonly onArchived: () => void
	readonly share?: ShareTarget
}

const IssueMenu = ({ issue, onDeleted, onArchived, share }: Props) => {
	const deleteIssue = useDeleteIssue()
	const archiveIssue = useArchiveIssue()
	const [open, setOpen] = useState(false)
	const [confirming, setConfirming] = useState(false)
	const [deleting, setDeleting] = useState(false)
	const [sharing, setSharing] = useState(false)
	const [editing, setEditing] = useState(false)

	const onOpenChange = (next: boolean) => {
		if (deleting) return
		setOpen(next)
		if (!next) setConfirming(false)
	}

	const onArchive = async () => {
		const archived = !issue.archived
		const result = await archiveIssue(issue.id, archived)

		if (!result.success) {
			Toast.show.error(result.error.message)
			return
		}

		Toast.show.success(archived ? 'Archived.' : 'Restored.')
		if (archived) onArchived()
	}

	const onDelete = async () => {
		setDeleting(true)
		const result = await deleteIssue(issue.id)
		setDeleting(false)

		if (!result.success) {
			Toast.show.error(result.error.message)
			return
		}

		setOpen(false)
		Toast.show.success('Deleted.')
		onDeleted()
	}

	return (
		<>
			<DropdownMenu.Root open={open} onOpenChange={onOpenChange}>
				<DropdownMenu.Trigger asChild>
					<Button tone='ghost' size='icon' aria-label='More actions'>
						<MoreHorizontal data-slot='icon' />
					</Button>
				</DropdownMenu.Trigger>

				<DropdownMenu.Content align='end'>
					{confirming ? (
						<>
							<DropdownMenu.Label className='text-sm font-normal'>Delete this issue?</DropdownMenu.Label>
							<DropdownMenu.Item
								ref={focusOnMount}
								disabled={deleting}
								onSelect={event => {
									event.preventDefault()
									setConfirming(false)
								}}
							>
								Keep
							</DropdownMenu.Item>
							<DropdownMenu.Item
								className='text-destructive'
								disabled={deleting}
								onSelect={event => {
									event.preventDefault()
									void onDelete()
								}}
							>
								{deleting ? 'Deleting…' : 'Delete'}
							</DropdownMenu.Item>
						</>
					) : (
						<>
							<DropdownMenu.Item className='gap-2' onSelect={() => setEditing(true)}>
								<Pencil className='size-4' />
								Edit
							</DropdownMenu.Item>
							{share && (
								<DropdownMenu.Item className='gap-2' onSelect={() => setSharing(true)}>
									<Link2 className='size-4' />
									Share
								</DropdownMenu.Item>
							)}
							<DropdownMenu.Item className='gap-2' onSelect={() => void onArchive()}>
								{issue.archived ? <ArchiveRestore className='size-4' /> : <Archive className='size-4' />}
								{issue.archived ? 'Restore' : 'Archive'}
							</DropdownMenu.Item>
							<DropdownMenu.Item
								className='text-destructive gap-2'
								onSelect={event => {
									event.preventDefault()
									setConfirming(true)
								}}
							>
								<Trash2 className='size-4' />
								Delete
							</DropdownMenu.Item>
						</>
					)}
				</DropdownMenu.Content>
			</DropdownMenu.Root>
			<EditIssueSheet issue={issue} open={editing} onOpenChange={setEditing} />
			{share && <ShareSheetPanel target={share} open={sharing} onOpenChange={setSharing} />}
		</>
	)
}

export { IssueMenu }
