import type { Wayfinder } from '@thom/desktop-core/domain/ticket'
import { FlaskConical, Map, MessagesSquare, Search, SquareCheck } from 'lucide-static'
import { useIntlayer } from 'solid-intlayer'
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
		<span class='border-line text-muted inline-flex items-center gap-[5px] border px-1.5 py-0.5 font-mono text-[11px]/4'>
			<Icon svg={GLYPHS[props.kind]} class='size-3' />
			{content.wayfinders[props.kind].value}
		</span>
	)
}

export { WayfinderChip }
