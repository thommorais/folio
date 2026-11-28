import { html, type TemplateResult } from 'lit'
import { unsafeSVG } from 'lit/directives/unsafe-svg.js'
import { tv } from 'tailwind-variants'
import { isPlacing, type WidgetState } from '../../../domain/value-objects/widget-state.vo'
import { iconChat, iconDoc, iconMenu } from '../icons/widget.icons'

export type ButtonRenderer = {
	renderDock: (state: WidgetState) => TemplateResult
}

const dockButton = tv({
	base: 'dock-btn',
	variants: {
		active: {
			true: 'dock-btn-active',
		},
	},
})

export const createButtonRenderer = (): ButtonRenderer => ({
	renderDock: (state: WidgetState): TemplateResult => {
		const toolIsDoc = state.lastTool === 'doc'
		const toolArmed = isPlacing(state)
		const toolLabel = toolIsDoc ? 'documentation' : 'comment'

		return html`
			<div class="dock-pill">
				<button
					class="${dockButton({ active: toolArmed })}"
					id="dock-tool-btn"
					aria-pressed="${toolArmed}"
					aria-label="${toolArmed ? `Cancel ${toolLabel} placement` : `Add a ${toolLabel} to the page`}"
				>
					${unsafeSVG(toolIsDoc ? iconDoc : iconChat)}
				</button>
				<button
					class="${dockButton({ active: state.menu.isOpen })}"
					id="dock-menu-btn"
					aria-expanded="${state.menu.isOpen}"
					aria-label="${state.menu.isOpen ? 'Close menu' : 'Open menu'}"
				>
					${unsafeSVG(iconMenu)}
					${state.isOpen ? html`<span class="dock-dot"></span>` : ''}
				</button>
			</div>
		`
	},
})
