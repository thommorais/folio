import { useIntlayer } from 'solid-intlayer'
import { Plus } from '_/assets/phosphor'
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
			class='border-line grid h-12 shrink-0 grid-cols-[1fr_auto_1fr] items-center gap-4 border-b px-3'
		>
			<h1 id='tickets-title' class='text-strong pl-[calc(var(--shell-inset,0px)+0.25rem)] text-[15px] font-semibold'>
				{content.title.value}
			</h1>
			<Segmented.Root defaultValue='list' value={props.view} onValueChange={value => props.onView(value as TicketView)}>
				<Segmented.List aria-label={content.views.value}>
					<Segmented.Trigger value='list'>{content.list.value}</Segmented.Trigger>
					<Segmented.Trigger value='board'>{content.board.value}</Segmented.Trigger>
					<Segmented.Trigger value='map'>{content.map.value}</Segmented.Trigger>
				</Segmented.List>
			</Segmented.Root>
			<Button tone='primary' class='shrink-0 justify-self-end' onClick={() => props.onNew()}>
				<Icon svg={Plus} />
				{content.newTicket.value}
			</Button>
		</header>
	)
}

export { TicketsHeader }
export type { TicketView }
