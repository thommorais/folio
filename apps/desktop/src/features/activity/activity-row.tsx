import { createSignal, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { appLink } from '_/app/route-paths'
import { ArrowBendDownRight, CaretDown, CaretUp, GitBranch } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { Markdown } from '_/components/markdown/markdown'
import { KindLabel } from '_/components/records/kind'
import type { DigestItem } from '_/features/project/digest'

const timeOf = (date: Date) => new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit' }).format(date)

const ActivityRow = (props: {
	readonly item: DigestItem
	readonly open: boolean
	readonly onToggle: () => void
}) => {
	const content = useIntlayer('activity')
	const [copied, setCopied] = createSignal(false)
	const href = () => props.item.href ?? props.item.target?.href

	const copy = async (path: string) => {
		await navigator.clipboard.writeText(appLink(path))
		setCopied(true)
		setTimeout(() => setCopied(false), 1500)
	}

	return (
		<li class='border-line border-b'>
			<div class='relative flex items-start gap-3 py-2.5'>
				<time class='text-faint w-10 shrink-0 font-mono text-[11px]/4' datetime={props.item.at.toISOString()}>
					{timeOf(props.item.at)}
				</time>
				<KindLabel kind={props.item.kind} />
				<div class='flex min-w-0 flex-1 flex-col items-start gap-1'>
					<button
						type='button'
						aria-expanded={props.open ? 'true' : 'false'}
						class='text-fg text-left text-[13px]/[17px] before:absolute before:inset-0'
						onClick={() => props.onToggle()}
					>
						{props.item.headline}
					</button>
					<Show when={props.item.target}>
						{target => (
							<a
								href={target().href}
								class='text-muted hover:text-fg relative flex max-w-full items-center gap-2 text-xs'
							>
								<Icon svg={ArrowBendDownRight} class='text-faint size-3' />
								<span class='truncate'>{target().label}</span>
							</a>
						)}
					</Show>
					<Show when={props.item.reference}>
						{reference => (
							<span class='bg-dim text-muted inline-flex items-center gap-[5px] rounded-[4px] px-1.5 py-0.5 font-mono text-[11px]/[15px]'>
								<Icon svg={GitBranch} class='size-3' />
								{reference()}
							</span>
						)}
					</Show>
					<Show when={props.item.detail}>
						{detail => <span class='text-muted font-mono text-[11px]'>{detail()}</span>}
					</Show>
				</div>
				<Icon svg={props.open ? CaretUp : CaretDown} class='text-faint size-[13px]' />
			</div>
			<Show when={props.open}>
				<div class='flex flex-col gap-2 pr-[25px] pb-3 pl-40'>
					<Show when={props.item.body}>
						{body => <Markdown source={body()} class='max-h-96 overflow-y-auto' />}
					</Show>
					<Show when={href()}>
						{path => (
							<div class='flex items-center gap-3 text-xs'>
								<a href={path()} class='text-fg hover:underline'>
									{content.openPermalink.value}
								</a>
								<button type='button' class='text-muted hover:text-fg' onClick={() => void copy(path())}>
									{copied() ? content.copied.value : content.copyLink.value}
								</button>
							</div>
						)}
					</Show>
				</div>
			</Show>
		</li>
	)
}

export { ActivityRow }
