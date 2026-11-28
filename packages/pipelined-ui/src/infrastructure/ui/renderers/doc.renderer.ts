import { html, nothing, type TemplateResult } from 'lit'
import { unsafeSVG } from 'lit/directives/unsafe-svg.js'
import { tv } from 'tailwind-variants'
import type { ResolvedPin } from '../../../application/ports/anchor.port'
import type { Correction } from '../../../domain/entities/correction.entity'
import type { Doc } from '../../../domain/entities/doc.entity'
import type { AuthorId, AuthorNamer } from '../../../domain/value-objects/author.vo'
import { isSelf } from '../../../domain/value-objects/author.vo'
import type { WidgetUser } from '../../../domain/value-objects/user.vo'
import { formatRelative } from '../../utils/date.utils'
import { initialsOf } from '../../utils/text.utils'
import { FLOATING_PANEL_COMPOUND_VARIANTS, placeAroundPoint } from '../../utils/viewport-placement.utils'
import { iconCheck, iconClose, iconDismiss, iconTrash } from '../icons/widget.icons'
import { renderComposerForm } from './composer-form.renderer'

type DocRenderer = {
	renderDoc: (doc: Doc, position: ResolvedPin) => TemplateResult
}

const ESTIMATED_SIZE = { width: 336, height: 320 }

const docPanel = tv({
	base: 'thread doc-panel',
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

const docAction = tv({
	base: 'thread-action',
})

const correctionBadge = tv({
	base: 'correction-badge',
	variants: {
		status: {
			accepted: 'correction-badge-accepted',
			dismissed: 'correction-badge-dismissed',
			pending: '',
		},
	},
})

// Author gating (accept/dismiss a pending correction, delete a correction, delete the doc) is
// enforced by comparing the typed name in `correction-author` (see submit.handler.ts /
// click.handler.ts) against the stored author string on the record, at action time. There is no
// persistent identity in this app, so every gated action re-reads that single input's live value -
// buttons are always rendered and the click handler is the source of truth for the check.
/**
 * Actions are rendered only for the person entitled to them: the doc's author
 * adjudicates a suggestion (accept / dismiss), while a suggestion is deleted by
 * whoever wrote it. The click handler re-checks both — this only stops offering
 * a button that would be refused.
 */
const renderCorrection = (
	correction: Correction,
	docId: string,
	docAuthor: AuthorId | null,
	authorNameOf: AuthorNamer,
	currentUser: WidgetUser | null,
): TemplateResult => html`
	<article class="correction">
		<header class="message-header">
			<span class="message-avatar" aria-hidden="true">${initialsOf(authorNameOf(correction.author))}</span>
			<span class="message-author">${authorNameOf(correction.author)}</span>
			<span class="message-time">${formatRelative(correction.timestamp)}</span>
			${
				correction.status !== 'pending'
					? html`<span class="${correctionBadge({ status: correction.status })}">${correction.status}</span>`
					: nothing
			}
		</header>
		<p class="message-content">${correction.content}</p>
		<div class="correction-actions">
			${
				correction.status === 'pending' && isSelf(docAuthor, currentUser)
					? html`
						<button
							class="correction-action"
							data-accept-correction="${correction.id}"
							data-doc-id="${docId}"
							aria-label="Accept correction"
							title="Accept correction"
						>
							${unsafeSVG(iconCheck)} Accept
						</button>
						<button
							class="correction-action"
							data-dismiss-correction="${correction.id}"
							data-doc-id="${docId}"
							aria-label="Dismiss correction"
							title="Dismiss correction"
						>
							${unsafeSVG(iconDismiss)} Dismiss
						</button>
					`
					: nothing
			}
			${
				isSelf(correction.author, currentUser)
					? html`
						<button
							class="correction-action"
							data-delete-correction="${correction.id}"
							data-doc-id="${docId}"
							aria-label="Delete correction"
							title="Delete correction"
						>
							${unsafeSVG(iconTrash)} Delete
						</button>
					`
					: nothing
			}
		</div>
	</article>
`

const createDocRenderer = (authorNameOf: AuthorNamer, currentUser: WidgetUser | null): DocRenderer => ({
	renderDoc: (doc, position) => {
		const placement = placeAroundPoint(position.x, position.y, ESTIMATED_SIZE)

		return html`
			<div
				class="${docPanel({ horizontal: placement.horizontal, vertical: placement.vertical })}"
				style="left: ${position.x}px; top: ${position.y}px;"
				data-doc-panel="${doc.id}"
			>
				<div class="thread-actions">
					${
						// Only the doc's author may remove it.
						isSelf(doc.author, currentUser)
							? html`
								<button
									class="${docAction({})}"
									data-delete-doc="${doc.id}"
									aria-label="Delete documentation"
									title="Delete documentation"
								>
									${unsafeSVG(iconTrash)}
								</button>
							`
							: nothing
					}
					<button class="${docAction({})}" data-close-doc aria-label="Close" title="Close">${unsafeSVG(iconClose)}</button>
				</div>

				<div class="thread-messages">
					<article class="message">
						<header class="message-header">
							<span class="message-avatar" aria-hidden="true">${initialsOf(authorNameOf(doc.author))}</span>
							<span class="message-author">${authorNameOf(doc.author)}</span>
							<span class="message-time">${formatRelative(doc.createdAt)}</span>
						</header>
						<p class="message-content">${doc.content}</p>
					</article>

					${
						doc.corrections.length > 0
							? html`<div class="correction-list">${doc.corrections.map(correction =>
									renderCorrection(correction, doc.id, doc.author, authorNameOf, currentUser),
								)}</div>`
							: nothing
					}
				</div>

				${renderComposerForm({
					formClass: 'thread-reply',
					formId: `correction-form-${doc.id}`,
					textareaId: 'correction-input',
					placeholder: 'Suggest a correction...',
					submitLabel: 'Send correction',
					correctionDocId: doc.id,
				})}
			</div>
		`
	},
})

export { createDocRenderer }
export type { DocRenderer }
