import type { JSX } from '@solidjs/web'
import type { List, ListItem, RootContent, Table } from 'mdast'
import { fromMarkdown } from 'mdast-util-from-markdown'
import { gfmFromMarkdown } from 'mdast-util-gfm'
import { gfm } from 'micromark-extension-gfm'
import { For, Show } from 'solid-js'
import { cn } from 'tailwind-variants'
import { headingId, nodeText } from './heading'
import { markdownHref } from './href'

const parse = (source: string) =>
	fromMarkdown(source, { extensions: [gfm()], mdastExtensions: [gfmFromMarkdown()] }).children

const LINK = 'underline decoration-faint underline-offset-2 hover:decoration-fg'

const each = (nodes: readonly RootContent[]) => <For each={nodes}>{node => render(node)}</For>

const listItem = (item: ListItem) => (
	<li class={cn('pl-1', typeof item.checked === 'boolean' && '-ml-5 list-none')}>
		<Show when={typeof item.checked === 'boolean'}>
			<input type='checkbox' checked={item.checked === true} disabled class='mr-2 align-middle' />
		</Show>
		{each(item.children)}
	</li>
)

const list = (node: List) =>
	node.ordered ? (
		<ol start={node.start ?? 1} class='flex list-decimal flex-col gap-1 pl-5'>
			<For each={node.children}>{listItem}</For>
		</ol>
	) : (
		<ul class='flex list-disc flex-col gap-1 pl-5'>
			<For each={node.children}>{listItem}</For>
		</ul>
	)

const table = (node: Table) => {
	const [head, ...body] = node.children

	return (
		<div class='overflow-x-auto'>
			<table class='border-line w-full border-collapse border text-[13px]'>
				<Show when={head}>
					{row => (
						<thead>
							<tr class='border-line border-b'>
								<For each={row().children}>
									{cell => <th class='border-line border-r px-2 py-1 text-left font-medium'>{each(cell.children)}</th>}
								</For>
							</tr>
						</thead>
					)}
				</Show>
				<tbody>
					<For each={body}>
						{row => (
							<tr class='border-line border-b'>
								<For each={row.children}>
									{cell => <td class='border-line border-r px-2 py-1'>{each(cell.children)}</td>}
								</For>
							</tr>
						)}
					</For>
				</tbody>
			</table>
		</div>
	)
}

const link = (url: string, children: JSX.Element) => {
	const target = markdownHref(url)
	if (!target) return <span>{children}</span>
	return target.external ? (
		<a href={target.href} target='_blank' rel='noreferrer' class={LINK}>
			{children}
		</a>
	) : (
		<a href={target.href} class={LINK}>
			{children}
		</a>
	)
}

const render = (node: RootContent): JSX.Element => {
	switch (node.type) {
		case 'paragraph':
			return <p>{each(node.children)}</p>
		case 'heading': {
			const id = headingId(nodeText(node))
			return node.depth === 1 ? (
				<h3 id={id} class='text-strong pt-2 text-base font-medium'>
					{each(node.children)}
				</h3>
			) : node.depth === 2 ? (
				<h4 id={id} class='text-fg pt-2 text-[15px] font-medium'>
					{each(node.children)}
				</h4>
			) : (
				<h5 id={id} class='text-fg pt-1 text-sm font-medium'>
					{each(node.children)}
				</h5>
			)
		}
		case 'blockquote':
			return <blockquote class='border-line text-muted border-l-2 pl-3'>{each(node.children)}</blockquote>
		case 'list':
			return list(node)
		case 'code':
			return (
				<pre class='border-line bg-dim/40 overflow-x-auto border p-3 font-mono text-xs/5'>
					<code>{node.value}</code>
				</pre>
			)
		case 'thematicBreak':
			return <hr class='border-line' />
		case 'table':
			return table(node)
		case 'html':
			return <span class='font-mono text-xs'>{node.value}</span>
		case 'text':
			return node.value
		case 'emphasis':
			return <em>{each(node.children)}</em>
		case 'strong':
			return <strong class='font-medium'>{each(node.children)}</strong>
		case 'delete':
			return <del>{each(node.children)}</del>
		case 'inlineCode':
			return <code class='bg-dim px-1 font-mono text-[0.9em]'>{node.value}</code>
		case 'break':
			return <br />
		case 'link':
			return link(node.url, each(node.children))
		case 'image':
			return link(node.url, node.alt || node.url)
		case 'linkReference':
			return <span>{each(node.children)}</span>
		default:
			return null
	}
}

const Markdown = (props: { readonly source: string; readonly class?: string }) => (
	<div class={cn('text-fg flex flex-col gap-3 text-sm/[1.6] select-text', props.class)}>
		{each(parse(props.source))}
	</div>
)

export { Markdown }
