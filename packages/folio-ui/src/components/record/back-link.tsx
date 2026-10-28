import { Link, useCanGoBack, useRouter } from '@tanstack/react-router'

type Props = {
	readonly to: string
	readonly label: string
}

// The desktop shell has no browser back button, so this link stands in for it
// and only falls back to `to` when the view was the first one opened.
const BackLink = ({ to, label }: Props) => {
	const router = useRouter()
	const canGoBack = useCanGoBack()

	return (
		<Link
			to={to}
			onClick={event => {
				if (!canGoBack) return
				event.preventDefault()
				router.history.back()
			}}
			className='text-dimmer hover:text-foreground text-xs transition-colors'
		>
			← {canGoBack ? 'Back' : label}
		</Link>
	)
}

export { BackLink }
