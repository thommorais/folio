import { html, type TemplateResult } from 'lit'
import { unsafeSVG } from 'lit/directives/unsafe-svg.js'
import { tv } from 'tailwind-variants'
import { groupBySection, shortcutCommands, WIDGET_COMMANDS } from '../../../domain/services/menu.service'
import type { MenuCommand } from '../../../domain/value-objects/menu-state.vo'
import type { WidgetState } from '../../../domain/value-objects/widget-state.vo'
import { iconFor } from '../icons/icon-map'

type MenuRenderer = {
	renderMenu: (state: WidgetState, visible: ReadonlyArray<MenuCommand>) => TemplateResult
}

const menuRow = tv({
	base: 'menu-row',
	variants: {
		selected: {
			true: 'menu-row-selected',
		},
	},
})

const shortcutButton = tv({
	base: 'menu-shortcut',
	variants: {
		active: {
			true: 'menu-shortcut-active',
		},
	},
})

const isCommandActive = (state: WidgetState, command: MenuCommand): boolean => {
	if (command.id === 'comment') return state.mode === 'arming-thread'
	if (command.id === 'doc') return state.mode === 'arming-doc'
	if (command.id === 'threads') return state.isOpen && state.activePanelTab === 'thread'
	if (command.id === 'docs-list') return state.isOpen && state.activePanelTab === 'doc'
	if (command.id === 'show-resolved') return state.showResolved
	return false
}

const renderShortcuts = (state: WidgetState): TemplateResult => html`
	<div class="menu-section">
		<p class="menu-section-title">Shortcuts</p>
		<div class="menu-shortcuts">
			${shortcutCommands(WIDGET_COMMANDS).map(
				command => html`
					<button
						class="${shortcutButton({ active: isCommandActive(state, command) })}"
						data-command="${command.id}"
						title="${command.label}"
						aria-label="${command.label}"
					>
						${unsafeSVG(iconFor(command.icon))}
					</button>
				`,
			)}
		</div>
	</div>
`

const renderRow = (state: WidgetState, command: MenuCommand, index: number): TemplateResult => html`
	<button
		class="${menuRow({ selected: index === state.menu.selectedIndex })}"
		data-command="${command.id}"
		data-command-index="${index}"
		aria-pressed="${isCommandActive(state, command)}"
	>
		<span class="menu-row-icon">${unsafeSVG(iconFor(command.icon))}</span>
		<span class="menu-row-label">${command.label}</span>
		<kbd class="menu-kbd">${command.shortcut}</kbd>
	</button>
`

const createMenuRenderer = (): MenuRenderer => ({
	renderMenu: (state, visible): TemplateResult => {
		let index = -1

		return html`
			<div class="menu" role="dialog" aria-label="Pipelined menu">
				<div class="menu-head">
					<span class="menu-brand">Pipelined</span>
				</div>
				<div class="menu-search">
					<input
						id="menu-search-input"
						class="menu-search-input"
						type="text"
						placeholder="What do you need?"
						autocomplete="off"
						.value="${state.menu.query}"
						aria-label="Search commands"
					/>
					<kbd class="menu-kbd">Esc</kbd>
				</div>
				<div class="menu-body">
					${state.menu.query ? '' : renderShortcuts(state)}
					${
						visible.length === 0
							? html`<p class="menu-empty">No matching commands</p>`
							: groupBySection(visible).map(
									([section, commands]) => html`
										<div class="menu-section">
											<p class="menu-section-title">${section}</p>
											${commands.map(command => {
												index += 1
												return renderRow(state, command, index)
											})}
										</div>
									`,
								)
					}
				</div>
			</div>
		`
	},
})

export { createMenuRenderer }
export type { MenuRenderer }
