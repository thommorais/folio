import { html, nothing, type TemplateResult } from 'lit'
import { unsafeSVG } from 'lit/directives/unsafe-svg.js'
import { tv } from 'tailwind-variants'
import type { ResolvedPin } from '../../../application/ports/anchor.port'
import type { ThreadMessage } from '../../../domain/entities/message.entity'
import type { Thread } from '../../../domain/entities/thread.entity'
import type { AuthorNamer } from '../../../domain/value-objects/author.vo'
import { isSelf } from '../../../domain/value-objects/author.vo'
import type { WidgetUser } from '../../../domain/value-objects/user.vo'
import { formatRelative } from '../../utils/date.utils'
import { initialsOf } from '../../utils/text.utils'
import { FLOATING_PANEL_COMPOUND_VARIANTS, placeAroundPoint } from '../../utils/viewport-placement.utils'
import { iconCheck, iconClose, iconTrash } from '../icons/widget.icons'
import { renderComposerForm } from './composer-form.renderer'

type ThreadRenderer = {
	renderThread: (thread: Thread, position: ResolvedPin) => TemplateResult
}

const ESTIMATED_SIZE = { width: 336, height: 280 }

const threadPanel = tv({
	base: 'thread',
	variants: {
		horizontal: {
			left: 'thread-left',
			right: '',
		},
		vertical: {
			above: 'thread-above',
			below: 'thread-below',
		},
	},
	compoundVariants: FLOATING_PANEL_COMPOUND_VARIANTS,
})

const threadAction = tv({
	base: 'thread-action',
	variants: {
		on: {
			true: 'thread-action-on',
		},
	},
})

/**
 * The delete button is offered only to the message's own author. Deleting the
 * first message deletes the whole thread, so that too belongs to whoever
 * started it. The click handler re-checks; this only stops offering a button
 * that would be refused.
 */
const renderMessage = (
	message: ThreadMessage,
	isFirst: boolean,
	threadId: string,
	authorNameOf: AuthorNamer,
	currentUser: WidgetUser | null,
): TemplateResult => html`
	<article class="message">
		<header class="message-header">
			<span class="message-avatar" aria-hidden="true">${initialsOf(authorNameOf(message.author))}</span>
			<span class="message-author">${authorNameOf(message.author)}</span>
			<span class="message-time">${formatRelative(message.timestamp)}</span>
			${
				isSelf(message.author, currentUser)
					? html`
						<button
							class="message-remove"
							data-remove-message="${message.id}"
							data-thread-id="${threadId}"
							aria-label="${isFirst ? 'Delete thread' : 'Delete reply'}"
							title="${isFirst ? 'Delete thread' : 'Delete reply'}"
						>
							${unsafeSVG(iconTrash)}
						</button>
					`
					: nothing
			}
		</header>
		<p class="message-content">${message.content}</p>
	</article>
`

const createThreadRenderer = (authorNameOf: AuthorNamer, currentUser: WidgetUser | null): ThreadRenderer => ({
	renderThread: (thread, position) => {
		const placement = placeAroundPoint(position.x, position.y, ESTIMATED_SIZE)

		return html`
		<div
			class="${threadPanel({ horizontal: placement.horizontal, vertical: placement.vertical })}"
			style="left: ${position.x}px; top: ${position.y}px;"
			data-thread-panel="${thread.id}"
		>
			<div class="thread-actions">
				<button
					class="${threadAction({ on: thread.resolved })}"
					data-resolve-thread="${thread.id}"
					aria-pressed="${thread.resolved}"
					aria-label="${thread.resolved ? 'Reopen thread' : 'Mark resolved'}"
					title="${thread.resolved ? 'Reopen thread' : 'Mark resolved'}"
				>
					${unsafeSVG(iconCheck)}
				</button>
				<button class="${threadAction({})}" data-close-thread aria-label="Close thread" title="Close">
					${unsafeSVG(iconClose)}
				</button>
			</div>

			<div class="thread-messages">
				${thread.messages.map((message, index) => renderMessage(message, index === 0, thread.id, authorNameOf, currentUser))}
			</div>

			${renderComposerForm({
				formClass: 'thread-reply',
				formId: `reply-form-${thread.id}`,
				textareaId: 'reply-input',
				placeholder: 'Reply...',
				submitLabel: 'Send reply',
				threadId: thread.id,
			})}
		</div>
	`
	},
})

export { createThreadRenderer }
export type { ThreadRenderer }
