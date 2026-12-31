import type { ActivityKind } from '@thom/desktop-core/domain/activity'
import { useIntlayer } from 'solid-intlayer'
import { cn } from 'tailwind-variants'
import {
	ArrowsLeftRight as ArrowRightLeft,
	Checks as CheckCheck,
	FileTextThin as FileText,
	ChatTextThin as MessageSquare,
	Chats as MessagesSquare,
	NotebookThin as Notebook,
	Scales as Scale,
	Scroll as ScrollText,
	ShieldCheckThin as ShieldCheck,
} from '_/assets/phosphor'
import { Icon } from '_/components/icon'

const GLYPHS: Record<ActivityKind, { readonly svg: string; readonly color: string }> = {
	log: { svg: ScrollText, color: 'text-muted' },
	handoff: { svg: ArrowRightLeft, color: 'text-amber' },
	resolution: { svg: CheckCheck, color: 'text-muted' },
	journal: { svg: Notebook, color: 'text-muted' },
	doc: { svg: FileText, color: 'text-muted' },
	decision: { svg: Scale, color: 'text-muted' },
	interview: { svg: MessagesSquare, color: 'text-amber' },
	feedback: { svg: MessageSquare, color: 'text-muted' },
	verify: { svg: ShieldCheck, color: 'text-red' },
	flag: { svg: ShieldCheck, color: 'text-amber' },
}

const KindLabel = (props: { readonly kind: ActivityKind; readonly class?: string }) => {
	const content = useIntlayer('records')

	return (
		<span class={cn('text-muted flex w-24 shrink-0 items-center gap-1.5 font-mono text-[11px]/4', props.class)}>
			<Icon svg={GLYPHS[props.kind].svg} class={cn('size-[13px]', GLYPHS[props.kind].color)} />
			{content.kinds[props.kind].value}
		</span>
	)
}

const KindGlyph = (props: { readonly kind: ActivityKind; readonly class?: string }) => {
	const content = useIntlayer('records')

	return (
		<Icon
			svg={GLYPHS[props.kind].svg}
			label={content.kinds[props.kind].value}
			class={cn('size-4', GLYPHS[props.kind].color, props.class)}
		/>
	)
}

export { KindGlyph, KindLabel }
