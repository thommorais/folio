import { Check, Copy } from 'lucide-react'
import { Button } from '@thom/folio-ui/components/ui/button'
import { Toast } from '@journ/bloom/toast'
import { useCopy } from '@thom/folio-ui/app/use-copy'

const CopyId = ({ id }: { readonly id: string }) => {
	const { copied, copy } = useCopy()

	return (
		<Button
			tone='outline'
			size='sm'
			onClick={() => {
				copy(id).catch(() => Toast.show.error('Could not copy the ID.'))
			}}
		>
			{copied ? <Check data-slot='icon' /> : <Copy data-slot='icon' />}
			{copied ? 'Copied' : 'Copy ID'}
		</Button>
	)
}

export { CopyId }
