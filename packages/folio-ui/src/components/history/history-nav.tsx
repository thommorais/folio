import { useRouter } from '@tanstack/react-router'
import { ChevronLeft, ChevronRight } from 'lucide-react'
import { useEffect, useState } from 'react'
import { Button } from '@thom/folio-ui/components/ui/button'
import { canGoBack, canGoForward, nextPosition, startPosition } from './history-position'

const HistoryNav = () => {
	const { history } = useRouter()
	const [position, setPosition] = useState(() => startPosition(history.location.state.__TSR_index ?? 0))

	useEffect(
		() =>
			history.subscribe(({ location, action }) => {
				setPosition(current => nextPosition(current, action.type, location.state.__TSR_index ?? 0))
			}),
		[history],
	)

	useEffect(() => {
		const listener = (event: KeyboardEvent) => {
			if (!event.metaKey || event.ctrlKey || event.altKey || event.shiftKey) return
			if (event.key !== '[' && event.key !== ']') return

			event.preventDefault()
			if (event.key === '[') history.back()
			else history.forward()
		}

		document.addEventListener('keydown', listener)
		return () => document.removeEventListener('keydown', listener)
	}, [history])

	return (
		<nav aria-label='History' className='flex shrink-0 items-center'>
			<Button
				tone='ghost'
				size='icon'
				aria-label='Back'
				aria-keyshortcuts='Meta+['
				disabled={!canGoBack(position)}
				onClick={() => history.back()}
				className='text-dim hover:text-foreground disabled:text-dim/40'
			>
				<ChevronLeft data-slot='icon' />
			</Button>
			<Button
				tone='ghost'
				size='icon'
				aria-label='Forward'
				aria-keyshortcuts='Meta+]'
				disabled={!canGoForward(position)}
				onClick={() => history.forward()}
				className='text-dim hover:text-foreground disabled:text-dim/40'
			>
				<ChevronRight data-slot='icon' />
			</Button>
		</nav>
	)
}

export { HistoryNav }
