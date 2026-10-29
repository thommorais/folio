import { html, nothing, type TemplateResult } from 'lit'
import { tv } from 'tailwind-variants'
import type { Doc } from '../../../domain/entities/doc.entity'
import type { Thread } from '../../../domain/entities/thread.entity'
import { firstAuthorId, messageCount } from '../../../domain/entities/thread.entity'
import type { AuthorNamer } from '../../../domain/value-objects/author.vo'
import type { Preferences } from '../../../domain/value-objects/preferences.vo'
import { displayName, type WidgetUser } from '../../../domain/value-objects/user.vo'
import type { PanelTab, PinKind } from '../../../domain/value-objects/widget-state.vo'
import { inboxTabOf, panelViewOf } from '../../../domain/value-objects/widget-state.vo'

const INBOX_TAB_LABELS: Record<PinKind, string> = {
	thread: 'Threads',
	doc: 'Docs',
}

import { formatRelative } from '../../utils/date.utils'
import { createHeaderRenderer } from './header.renderer'
import { createPreferencesRenderer } from './preferences.renderer'

const SIGN_OUT_ID = 'sign-out-btn'

type PanelRenderer = {
	renderPanel: (
		activeTab: PanelTab,
		threads: ReadonlyArray<Thread>,
		orphaned: ReadonlyArray<Thread>,
		showResolved: boolean,
		docs: ReadonlyArray<Doc>,
		preferences: Preferences,
	) => TemplateResult
}

const threadRow = tv({
	base: 'thread-row',
	variants: {
		resolved: {
			true: 'thread-row-resolved',
		},
	},
})

const panelTab = tv({
	base: 'panel-tab',
	variants: {
		active: {
			true: 'panel-tab-active',
		},
	},
})

const renderRow = (thread: Thread, authorNameOf: AuthorNamer): TemplateResult => html`
	<button class="${threadRow({ resolved: thread.resolved })}" data-open-thread="${thread.id}">
		<span class="thread-row-top">
			<span class="thread-row-author">${authorNameOf(firstAuthorId(thread))}</span>
			<span class="thread-row-time">${formatRelative(thread.createdAt)}</span>
		</span>
		<span class="thread-row-excerpt">${thread.messages[0]?.content ?? ''}</span>
		<span class="thread-row-meta">
			${messageCount(thread)} ${messageCount(thread) === 1 ? 'message' : 'messages'}
			${thread.resolved ? html`<span class="thread-row-badge">Resolved</span>` : nothing}
		</span>
	</button>
`

const renderDocRow = (doc: Doc, authorNameOf: AuthorNamer): TemplateResult => html`
	<button class="doc-row" data-open-doc="${doc.id}">
		<span class="thread-row-top">
			<span class="thread-row-author">${authorNameOf(doc.author)}</span>
			<span class="thread-row-time">${formatRelative(doc.createdAt)}</span>
		</span>
		<span class="thread-row-excerpt">${doc.content}</span>
		<span class="thread-row-meta">
			${doc.corrections.length} ${doc.corrections.length === 1 ? 'correction' : 'corrections'}
		</span>
	</button>
`

// Pinned to the bottom of the panel. Only shown when the widget owns the
// session: a host app that passes its own user signs out through its own UI,
// and clearing a session the widget never created is not ours to do.
const renderFooter = (currentUser: WidgetUser | null): TemplateResult | typeof nothing =>
	currentUser
		? html`
				<div class="panel-footer">
					<span class="panel-footer-user" title="${displayName(currentUser, 'Signed in')}">
						${displayName(currentUser, 'Signed in')}
					</span>
					<button class="panel-footer-action" id="${SIGN_OUT_ID}">Sign out</button>
				</div>
			`
		: nothing

const createPanelRenderer = (authorNameOf: AuthorNamer, currentUser: WidgetUser | null): PanelRenderer => {
	const headerRenderer = createHeaderRenderer()
	const preferencesRenderer = createPreferencesRenderer()

	return {
		renderPanel: (activeTab, threads, orphaned, showResolved, docs, preferences): TemplateResult => {
			// Preferences is its own panel, not a tab: it shares nothing with the
			// inbox's tab strip or counts, so stacking both rows only added noise.
			if (panelViewOf(activeTab) === 'preferences') {
				return html`
					<div class="panel">
						${headerRenderer.renderHeader(0, showResolved, activeTab)}
						${preferencesRenderer.renderPreferences(preferences)}
						${renderFooter(currentUser)}
					</div>
				`
			}

			const inboxTabKind = inboxTabOf(activeTab)

			return html`
				<div class="panel">
					${headerRenderer.renderHeader(inboxTabKind === 'thread' ? threads.length : docs.length, showResolved, activeTab)}
					<div class="panel-tabs" role="tablist" aria-label="Inbox">
						${(['thread', 'doc'] as ReadonlyArray<PinKind>).map(
							tab => html`
								<button
									class="${panelTab({ active: inboxTabKind === tab })}"
									data-panel-tab="${tab}"
									role="tab"
									aria-selected="${inboxTabKind === tab}"
								>
									${INBOX_TAB_LABELS[tab]}
								</button>
							`,
						)}
					</div>
					${
						inboxTabKind === 'thread'
							? html`
								<div class="threads-list">
									${
										threads.length === 0
											? html`<div class="empty-state">No threads yet. Click + then click anywhere on the page.</div>`
											: threads.map(thread => renderRow(thread, authorNameOf))
									}
								</div>
								${
									orphaned.length > 0
										? html`
												<div class="orphaned">
													<p class="orphaned-title">
														${orphaned.length} thread${orphaned.length === 1 ? '' : 's'} lost its anchor
													</p>
													<p class="orphaned-hint">The page content these were attached to has changed.</p>
												</div>
											`
										: nothing
								}
							`
							: html`
								<div class="threads-list">
									${
										docs.length === 0
											? html`<div class="empty-state">No documentation yet. Click the document icon then click anywhere on the page.</div>`
											: docs.map(doc => renderDocRow(doc, authorNameOf))
									}
								</div>
							`
					}
					${renderFooter(currentUser)}
				</div>
			`
		},
	}
}

export { createPanelRenderer, SIGN_OUT_ID }
export type { PanelRenderer }
