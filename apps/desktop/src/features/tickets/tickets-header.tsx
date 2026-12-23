import { Plus } from 'lucide-static'
import { useIntlayer } from 'solid-intlayer'
import { Icon } from '_/components/icon'
import { Button } from '_/components/ui/button'
import { Segmented } from '_/components/ui/segmented'

type TicketView = 'list' | 'board' | 'map'

type TicketsHeaderProps = {
	readonly view: TicketView
	readonly onView: (view: TicketView) => void
	readonly onNew: () => void
}

const TicketsHeader = (props: TicketsHeaderProps) => {
	const content = useIntlayer('tickets')

	return (
		<header
			data-tauri-drag-region
			class='border-line flex h-12 shrink-0 items-center gap-4 border-b pr-3 pl-[calc(var(--shell-inset,0px)+1rem)]'
		>
			<h1 id='tickets-title' class='text-strong text-[15px] font-medium'>
				{content.title.value}
			</h1>
			<Segmented.Root defaultValue='list' value={props.view} onValueChange={value => props.onView(value as TicketView)}>
				<Segmented.List aria-label={content.views.value}>
					<Segmented.Trigger value='list'>{content.list.value}</Segmented.Trigger>
					<Segmented.Trigger value='board'>{content.board.value}</Segmented.Trigger>
					<Segmented.Trigger value='map'>{content.map.value}</Segmented.Trigger>
				</Segmented.List>
			</Segmented.Root>
			<Button tone='primary' class='ml-auto shrink-0' onClick={() => props.onNew()}>
				<Icon svg={Plus} />
				{content.newTicket.value}
			</Button>
		</header>
	)
}

export { TicketsHeader }
export type { TicketView }
