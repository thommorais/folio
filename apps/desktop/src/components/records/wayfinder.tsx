import type { Wayfinder } from '@thom/desktop-core/domain/ticket'
import { useIntlayer } from 'solid-intlayer'
import {
	Flask as FlaskConical,
	MapTrifold as Map,
	Chats as MessagesSquare,
	MagnifyingGlass as Search,
	CheckSquare as SquareCheck,
} from '_/assets/phosphor'
import { Icon } from '_/components/icon'

const GLYPHS: Record<Wayfinder, string> = {
	map: Map,
	research: Search,
	prototype: FlaskConical,
	grilling: MessagesSquare,
	task: SquareCheck,
}

const WayfinderChip = (props: { readonly kind: Wayfinder }) => {
	const content = useIntlayer('records')

	return (
		<span class='border-line text-muted bg-raised inline-flex items-center gap-[5px] rounded-[4px] border px-1.5 py-0.5 font-mono text-[11px]/4'>
			<Icon svg={GLYPHS[props.kind]} class='size-3' />
			{content.wayfinders[props.kind].value}
		</span>
	)
}

export { WayfinderChip }
