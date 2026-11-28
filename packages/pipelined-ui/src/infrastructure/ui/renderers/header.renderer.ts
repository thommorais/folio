import { html, nothing, type TemplateResult } from 'lit'
import { unsafeSVG } from 'lit/directives/unsafe-svg.js'
import { tv } from 'tailwind-variants'
import type { PanelTab } from '../../../domain/value-objects/widget-state.vo'
import { panelViewOf } from '../../../domain/value-objects/widget-state.vo'
import { iconArrowLeft, iconChat, iconClose, iconDoc, iconGear } from '../icons/widget.icons'

const HEADER_ICONS: Record<PanelTab, string> = {
	thread: iconChat,
	doc: iconDoc,
	preferences: iconGear,
}

const HEADER_TITLES: Record<PanelTab, string> = {
	thread: 'Threads',
	doc: 'Docs',
	preferences: 'Preferences',
}

export type HeaderRenderer = {
	renderHeader: (count: number, showResolved: boolean, activeTab: PanelTab) => TemplateResult
}

const headerToggle = tv({
	base: 'header-toggle',
	variants: {
		on: {
			true: 'header-toggle-on',
		},
	},
})

export const createHeaderRenderer = (): HeaderRenderer => ({
	renderHeader: (count: number, showResolved: boolean, activeTab: PanelTab): TemplateResult => html`
		<div class="header">
			<div class="header-title">
				${
					// Preferences is a standalone panel, so it needs its own way back to
					// the inbox; the tab strip that used to serve that role is gone.
					panelViewOf(activeTab) === 'preferences'
						? html`
							<button class="header-back" data-panel-tab="thread" aria-label="Back to inbox">
								${unsafeSVG(iconArrowLeft)}
							</button>
						`
						: unsafeSVG(HEADER_ICONS[activeTab])
				}
				<h2>${HEADER_TITLES[activeTab]}</h2>
				${panelViewOf(activeTab) === 'preferences' ? nothing : html`<span class="badge">${count}</span>`}
			</div>
			<div class="header-actions">
				${
					activeTab === 'thread'
						? html`
							<button class="${headerToggle({ on: showResolved })}" id="show-resolved-btn" aria-pressed="${showResolved}">
								${showResolved ? 'Hide resolved' : 'Show resolved'}
							</button>
						`
						: nothing
				}
				<button class="header-close" id="panel-close-btn" aria-label="Close panel">${unsafeSVG(iconClose)}</button>
			</div>
		</div>
	`,
})
