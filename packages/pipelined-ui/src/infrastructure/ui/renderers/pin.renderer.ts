import { html, nothing, type TemplateResult } from 'lit'
import { unsafeSVG } from 'lit/directives/unsafe-svg.js'
import { tv } from 'tailwind-variants'
import type { ResolvedPin } from '../../../application/ports/anchor.port'
import type { Doc } from '../../../domain/entities/doc.entity'
import type { Thread } from '../../../domain/entities/thread.entity'
import { firstAuthorId, messageCount } from '../../../domain/entities/thread.entity'
import type { AuthorNamer } from '../../../domain/value-objects/author.vo'
import { DRAFT_PIN_ID, type DragState } from '../../../domain/value-objects/drag-state.vo'
import type { PinKind } from '../../../domain/value-objects/widget-state.vo'
import { initialsOf } from '../../utils/text.utils'
import { iconDoc } from '../icons/widget.icons'

type LocatedThread = {
	readonly thread: Thread
	readonly position: ResolvedPin | null
}

type LocatedDoc = {
	readonly doc: Doc
	readonly position: ResolvedPin | null
}

type PinRenderer = {
	renderPins: (
		located: ReadonlyArray<LocatedThread>,
		locatedDocs: ReadonlyArray<LocatedDoc>,
		activeThreadId: string | null,
		activeDocId: string | null,
		drag: DragState | null,
	) => TemplateResult
	renderDraftPin: (
		position: ResolvedPin | null,
		kind: PinKind,
		drag: DragState | null,
	) => TemplateResult | typeof nothing
}

const pinLabel = (thread: Thread, authorNameOf: AuthorNamer): string => {
	const count = messageCount(thread)
	const suffix = count > 1 ? `, ${count} messages` : ''

	return `Thread by ${authorNameOf(firstAuthorId(thread))}${suffix}`
}

const docLabel = (doc: Doc, authorNameOf: AuthorNamer): string => `Documentation by ${authorNameOf(doc.author)}`

const pin = tv({
	base: '-translate-x-1/2 -translate-y-full pointer-events-auto absolute h-8 w-8 cursor-grab touch-none border-none bg-transparent p-0',
	variants: {
		resolved: {
			true: 'opacity-70',
		},
		dragging: {
			true: 'z-10 cursor-grabbing [&>span]:scale-110 [&>span]:shadow-xl',
		},
	},
})

const pinAvatar = tv({
	base: 'flex h-8 w-8 items-center justify-center rounded-tl-full rounded-tr-full rounded-br-full rounded-bl-sm border-2 border-white bg-blue-600 font-semibold text-white text-xs shadow-md',
	variants: {
		active: {
			true: 'bg-zinc-900',
		},
		approximate: {
			true: 'border-dashed bg-zinc-400',
		},
	},
})

const docPinIcon = tv({
	base: 'flex h-8 w-8 items-center justify-center rounded-lg border-2 border-white bg-amber-600 text-white shadow-md [&_svg]:h-4 [&_svg]:w-4',
	variants: {
		active: {
			true: 'bg-zinc-900',
		},
		approximate: {
			true: 'border-dashed bg-zinc-400',
		},
	},
})

const createPinRenderer = (authorNameOf: AuthorNamer): PinRenderer => ({
	renderPins: (located, locatedDocs, activeThreadId, activeDocId, drag) => {
		// A pin being dragged tracks the cursor instead of its stored anchor.
		const placement = (id: string, position: ResolvedPin): string =>
			drag?.id === id
				? `left: ${drag.currentX}px; top: ${drag.currentY}px;`
				: `left: ${position.x}px; top: ${position.y}px;`

		return html`
		${located.map(({ thread, position }) =>
			position
				? html`
						<button
							class="${pin({ resolved: thread.resolved, dragging: drag?.id === thread.id })}"
							data-pin-id="${thread.id}"
							style="${placement(thread.id, position)}"
							title="${position.exact ? pinLabel(thread, authorNameOf) : `${pinLabel(thread, authorNameOf)} (approximate position)`}"
							aria-label="${pinLabel(thread, authorNameOf)}${position.exact ? '' : ', approximate position'}"
						>
							<span class="${pinAvatar({ active: activeThreadId === thread.id, approximate: !position.exact })}">
								${messageCount(thread) > 1 ? messageCount(thread) : initialsOf(authorNameOf(firstAuthorId(thread)))}
							</span>
						</button>
					`
				: nothing,
		)}
		${locatedDocs.map(({ doc, position }) =>
			position
				? html`
						<button
							class="${pin({ dragging: drag?.id === doc.id })}"
							data-doc-pin-id="${doc.id}"
							style="${placement(doc.id, position)}"
							title="${position.exact ? docLabel(doc, authorNameOf) : `${docLabel(doc, authorNameOf)} (approximate position)`}"
							aria-label="${docLabel(doc, authorNameOf)}${position.exact ? '' : ', approximate position'}"
						>
							<span class="${docPinIcon({ active: activeDocId === doc.id, approximate: !position.exact })}">
								${unsafeSVG(iconDoc)}
							</span>
						</button>
					`
				: nothing,
		)}
	`
	},

	renderDraftPin: (position, kind, drag) => {
		if (!position) return nothing

		const dragging = drag?.kind === 'draft'
		const style = dragging
			? `left: ${drag.currentX}px; top: ${drag.currentY}px;`
			: `left: ${position.x}px; top: ${position.y}px;`

		return html`
			<button
				type="button"
				class="${pin({ dragging })}"
				data-draft-pin-id="${DRAFT_PIN_ID}"
				style="${style}"
				aria-label="Drag to reposition this ${kind === 'doc' ? 'documentation' : 'comment'}"
			>
				${
					kind === 'doc'
						? html`<span class="${docPinIcon({})} bg-amber-600">${unsafeSVG(iconDoc)}</span>`
						: html`<span class="${pinAvatar({})} bg-blue-600 text-base">+</span>`
				}
			</button>
		`
	},
})

export { createPinRenderer }
export type { LocatedDoc, LocatedThread, PinRenderer }
