import { Check, Copy, Link2 } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { Button } from '@thom/folio-ui/components/ui/button'
import { Input } from '@journ/bloom/input'
import { Sheet } from '@thom/folio-ui/components/ui/sheet'
import { Toast } from '@journ/bloom/toast'
import { FieldError } from '@thom/folio-ui/components/issue/form-fields'
import { useShareLinks } from '@thom/folio-ui/app/use-share-links'
import {
	SHARE_LABEL_MAX,
	shareUrl,
	SHARE_KIND,
	type ShareLink,
	type ShareTarget,
} from '@thom/folio-domain/core/domain/share'
import { Status } from '@thom/folio-domain/lib/async-status'
import { webOrigin } from '@thom/folio-ui/routing/web-origin'

const formatDate = (date: Date): string =>
	date.toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' })

const formatVisit = (date: Date): string =>
	date.toLocaleString(undefined, { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' })

const copyLink = async (token: string): Promise<boolean> => {
	try {
		await navigator.clipboard.writeText(shareUrl(webOrigin(), token))
		return true
	} catch {
		return false
	}
}

const CopyButton = ({ token }: { readonly token: string }) => {
	const [copied, setCopied] = useState(false)

	useEffect(() => {
		if (!copied) return

		const timer = setTimeout(() => setCopied(false), 2000)

		return () => clearTimeout(timer)
	}, [copied])

	return (
		<Button
			tone='ghost'
			size='sm'
			onClick={async () => {
				if (await copyLink(token)) setCopied(true)
				else Toast.show.error('Could not copy the link.')
			}}
		>
			{copied ? <Check data-slot='icon' /> : <Copy data-slot='icon' />}
			{copied ? 'Copied' : 'Copy'}
		</Button>
	)
}

type RowProps = {
	readonly link: ShareLink
	readonly onRevoke: () => Promise<void>
}

const LinkRow = ({ link, onRevoke }: RowProps) => {
	const [confirming, setConfirming] = useState(false)
	const [revoking, setRevoking] = useState(false)

	return (
		<li className='flex items-center gap-3 px-4 py-3'>
			<div className='min-w-0 flex-1 space-y-0.5'>
				<p className='truncate text-sm'>{link.label}</p>
				<p className='text-dimmer text-xs'>
					Created {formatDate(link.createdAt)} ·{' '}
					{link.lastAccessedAt ? `opened ${formatVisit(link.lastAccessedAt)}` : 'never opened'}
				</p>
			</div>

			{confirming ? (
				<>
					<Button tone='ghost' size='sm' onClick={() => setConfirming(false)}>
						Keep
					</Button>
					<Button
						tone='coral'
						size='sm'
						pending={revoking}
						onClick={async () => {
							setRevoking(true)
							await onRevoke()
							setRevoking(false)
							setConfirming(false)
						}}
					>
						Revoke
					</Button>
				</>
			) : (
				<>
					<CopyButton token={link.token} />
					<Button tone='ghost' size='sm' onClick={() => setConfirming(true)}>
						Revoke
					</Button>
				</>
			)}
		</li>
	)
}

const SharePanel = ({ target }: { readonly target: ShareTarget }) => {
	const { state, create, revoke } = useShareLinks(target)
	const [label, setLabel] = useState('')
	const [error, setError] = useState<string>()
	const [creating, setCreating] = useState(false)
	const [missingLabel, setMissingLabel] = useState(false)
	const labelField = useRef<HTMLInputElement>(null)

	const what =
		target.kind === SHARE_KIND.ISSUE ? 'ticket, with its tickets, plans, docs and journal,' : 'plan and its tickets'

	const onSubmit = async (event: React.FormEvent<HTMLFormElement>) => {
		event.preventDefault()
		if (label.trim() === '') {
			setMissingLabel(true)
			labelField.current?.focus()
			return
		}

		setCreating(true)
		setError(undefined)
		const result = await create(label)
		setCreating(false)

		if (!result.success) {
			setError(result.error.message)
			return
		}

		setLabel('')
		if (await copyLink(result.value.token)) Toast.show.success('Link created and copied.')
		else Toast.show.success('Link created.')
	}

	return (
		<div className='flex h-full flex-col gap-6'>
			<Sheet.Header>
				<h2 className='font-serif text-lg'>Share</h2>
				<p className='text-dim text-sm'>
					Anyone with a link can read this {what} without signing in, until you revoke it.
				</p>
			</Sheet.Header>

			<form onSubmit={onSubmit} noValidate className='space-y-2'>
				<div className='flex gap-2'>
					<Input
						ref={labelField}
						type='text'
						name='label'
						value={label}
						onChange={event => {
							setLabel(event.target.value)
							setMissingLabel(false)
						}}
						placeholder='Who is this link for?'
						aria-label='Who is this link for?'
						maxLength={SHARE_LABEL_MAX}
						required
						aria-invalid={missingLabel || error ? true : undefined}
						aria-describedby={missingLabel ? 'share-label-error' : undefined}
					/>
					<Button type='submit' pending={creating} className='shrink-0'>
						Create link
					</Button>
				</div>
				{missingLabel && <FieldError id='share-label-error'>Name who the link is for.</FieldError>}
			</form>

			{error && <p className='text-destructive text-sm'>{error}</p>}

			<section className='space-y-2'>
				<h3 className='text-dim text-xs tracking-wide uppercase'>Links</h3>
				{state.status === Status.Failed && <p className='text-destructive text-sm'>{state.message}</p>}
				{state.status === Status.Ready && state.data.length === 0 && <p className='text-dim text-sm'>No links yet.</p>}
				{state.status === Status.Ready && state.data.length > 0 && (
					<ul className='border-border divide-border divide-y border'>
						{state.data.map(link => (
							<LinkRow
								key={link.id}
								link={link}
								onRevoke={async () => {
									const result = await revoke(link.id)
									if (result.success) Toast.show.success(`Revoked the link for ${link.label}.`)
									else Toast.show.error(result.error.message)
								}}
							/>
						))}
					</ul>
				)}
			</section>
		</div>
	)
}

type ControlledProps = {
	readonly target: ShareTarget
	readonly open: boolean
	readonly onOpenChange: (open: boolean) => void
}

const ShareSheetPanel = ({ target, open, onOpenChange }: ControlledProps) => (
	<Sheet.Root open={open} onOpenChange={onOpenChange}>
		<Sheet.Content title='Share'>{open && <SharePanel target={target} />}</Sheet.Content>
	</Sheet.Root>
)

const ShareSheet = ({ target }: { readonly target: ShareTarget }) => {
	const [open, setOpen] = useState(false)

	return (
		<>
			<Button tone='outline' size='sm' onClick={() => setOpen(true)}>
				<Link2 data-slot='icon' />
				Share
			</Button>
			<ShareSheetPanel target={target} open={open} onOpenChange={setOpen} />
		</>
	)
}

export { ShareSheet, ShareSheetPanel }
