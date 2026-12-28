import {
	isTerminal,
	relationCandidates,
	type RelationKind,
	RELATION_KINDS,
	type Ticket,
} from '@thom/desktop-core/domain/ticket'
import type { TicketsError } from '@thom/desktop-core/ports/tickets'
import { createMemo, createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { Plus, X } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { StatusGlyph } from '_/components/records/status'
import { Button } from '_/components/ui/button'
import { useFocusParam } from './focus-param'

const SHOWN_CANDIDATES = 6

type Relate = (kind: RelationKind, other: Ticket, linked: boolean) => Promise<TicketsError | undefined>

type RelationsProps = {
	readonly project: string
	readonly ticket: Ticket
	readonly tickets: readonly Ticket[]
	readonly onRelate: Relate
}

const RelationForm = (props: RelationsProps & { readonly onClose: () => void }) => {
	const content = useIntlayer('tickets')
	const [kind, setKind] = createSignal<RelationKind>('dependsOn')
	const [query, setQuery] = createSignal('')
	const [pending, setPending] = createSignal(false)
	const [error, setError] = createSignal<TicketsError>()
	const matches = createMemo(() => {
		const needle = query().trim().toLowerCase()
		return relationCandidates(props.tickets, props.ticket, kind()).filter(item =>
			item.title.toLowerCase().includes(needle),
		)
	})
	const add = async (other: Ticket | undefined) => {
		if (other === undefined || pending()) return
		setPending(true)
		setError(undefined)
		const failure = await props.onRelate(kind(), other, true)
		setPending(false)
		if (failure) {
			setError(failure)
			return
		}
		props.onClose()
	}

	return (
		<div
			role='group'
			aria-label={content.addRelation.value}
			class='border-line motion-safe:animate-folio-open flex flex-col gap-1.5 border p-2'
			onKeyDown={event => {
				if (event.key !== 'Escape') return
				event.preventDefault()
				props.onClose()
			}}
		>
			<select
				aria-label={content.relationKind.value}
				class='border-field text-fg h-7 w-full border bg-transparent px-1 text-xs'
				onChange={event => {
					setKind(event.currentTarget.value as RelationKind)
					setError(undefined)
				}}
			>
				<For each={RELATION_KINDS}>
					{value => (
						<option value={value} selected={value === kind()}>
							{content[value].value}
						</option>
					)}
				</For>
			</select>
			<input
				ref={element => queueMicrotask(() => element.focus())}
				type='search'
				aria-label={content.relationSearch.value}
				placeholder={content.relationSearch.value}
				value={query()}
				spellcheck={false}
				autocomplete='off'
				class='border-field text-fg placeholder:text-faint h-7 w-full border bg-transparent px-2 text-xs'
				onInput={event => {
					setQuery(event.currentTarget.value)
					setError(undefined)
				}}
				onKeyDown={event => {
					if (event.key !== 'Enter') return
					event.preventDefault()
					void add(matches()[0])
				}}
			/>
			<Show when={error()}>
				{failure => (
					<p role='alert' class='text-red text-[11px]'>
						{content.relationErrors[failure()].value}
					</p>
				)}
			</Show>
			<ul class='-mx-1 flex flex-col'>
				<For
					each={matches().slice(0, SHOWN_CANDIDATES)}
					fallback={<li class='text-muted px-1 py-1 text-xs'>{content.relationNoMatch.value}</li>}
				>
					{item => (
						<li>
							<button
								type='button'
								disabled={pending()}
								class='text-fg hover:bg-dim/60 flex w-full items-center gap-2 px-1 py-1 text-left text-xs disabled:opacity-50'
								onClick={() => void add(item)}
							>
								<StatusGlyph status={item.status} />
								<span class='truncate'>{item.title}</span>
							</button>
						</li>
					)}
				</For>
			</ul>
			<Show when={matches().length > SHOWN_CANDIDATES}>
				<p class='text-muted font-mono text-[11px]'>
					{content.moreSiblings({ count: String(matches().length - SHOWN_CANDIDATES) }).value}
				</p>
			</Show>
			<button type='button' class='text-muted hover:text-fg self-start text-[11px]' onClick={() => props.onClose()}>
				{content.draft.cancel.value}
			</button>
		</div>
	)
}

const Relations = (props: RelationsProps) => {
	const content = useIntlayer('tickets')
	const { hrefOf } = useFocusParam()
	const [adding, setAdding] = createSignal(false)
	const [error, setError] = createSignal<TicketsError>()
	let root: HTMLDivElement | undefined

	const linked = createMemo(() => {
		const { id, dependsOn, relatedTo } = props.ticket
		return {
			dependsOn: props.tickets.filter(item => dependsOn.includes(item.id)),
			blocks: props.tickets.filter(item => item.dependsOn.includes(id)),
			relatedTo: props.tickets.filter(item => relatedTo.includes(item.id) || item.relatedTo.includes(id)),
		}
	})
	const groups = () => RELATION_KINDS.filter(kind => linked()[kind].length > 0)
	const close = () => {
		setAdding(false)
		queueMicrotask(() => root?.querySelector<HTMLElement>('[data-add]')?.focus())
	}

	return (
		<div
			ref={element => {
				root = element
			}}
			class='flex flex-col gap-1.5'
		>
			<For each={groups()} fallback={<p class='text-muted text-xs'>{content.noRelations.value}</p>}>
				{kind => (
					<>
						<h3 class='text-muted pt-1 text-[11px]'>{content[kind].value}</h3>
						<ul class='flex flex-col'>
							<For each={linked()[kind]} keyed={item => item.id}>
								{item => (
									<li class='group hover:bg-dim/60 flex items-center'>
										<a
											href={hrefOf(props.project, item().slug)}
											class={`flex min-w-0 flex-1 items-center gap-2 px-1.5 py-1 text-xs ${isTerminal(item().status) ? 'text-muted' : 'text-fg'}`}
										>
											<StatusGlyph status={item().status} />
											<span class='truncate'>{item().title}</span>
										</a>
										<button
											type='button'
											aria-label={`${content.removeRelation.value}: ${item().title}`}
											title={content.removeRelation.value}
											class='text-muted hover:text-fg flex size-6 shrink-0 items-center justify-center opacity-0 transition-opacity group-hover:opacity-100 focus-visible:opacity-100'
											onClick={async () => setError(await props.onRelate(kind, item(), false))}
										>
											<Icon svg={X} class='size-3' />
										</button>
									</li>
								)}
							</For>
						</ul>
					</>
				)}
			</For>
			<Show when={error()}>
				{failure => (
					<p role='alert' class='text-red text-[11px]'>
						{content.relationErrors[failure()].value}
					</p>
				)}
			</Show>
			<Show
				when={adding()}
				fallback={
					<Button data-add='' tone='ghost' class='-ml-2.5 self-start' onClick={() => setAdding(true)}>
						<Icon svg={Plus} />
						{content.addRelation.value}
					</Button>
				}
			>
				<RelationForm {...props} onClose={close} />
			</Show>
		</div>
	)
}

export { Relations }
export type { Relate }
