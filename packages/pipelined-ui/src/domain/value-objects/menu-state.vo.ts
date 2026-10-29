import type { WidgetState } from './widget-state.vo'

export type CommandId = string

export type MenuCommand = {
	readonly id: CommandId
	readonly label: string
	readonly section: string
	readonly shortcut: string
	readonly icon: string
	readonly inShortcuts: boolean
}

export type MenuState = {
	readonly isOpen: boolean
	readonly query: string
	readonly selectedIndex: number
}

export const createInitialMenuState = (): MenuState => ({
	isOpen: false,
	query: '',
	selectedIndex: 0,
})

const withMenu = (state: WidgetState, menu: MenuState): WidgetState => ({ ...state, menu })

export const openMenu = (state: WidgetState): WidgetState =>
	withMenu(state, { isOpen: true, query: '', selectedIndex: 0 })

export const closeMenu = (state: WidgetState): WidgetState =>
	withMenu(state, { isOpen: false, query: '', selectedIndex: 0 })

export const setQuery = (state: WidgetState, query: string): WidgetState =>
	withMenu(state, { ...state.menu, query, selectedIndex: 0 })

export const filterCommands = (commands: ReadonlyArray<MenuCommand>, query: string): ReadonlyArray<MenuCommand> => {
	const needle = query.trim().toLowerCase()
	if (!needle) return commands

	return commands.filter(
		command => command.label.toLowerCase().includes(needle) || command.section.toLowerCase().includes(needle),
	)
}

export const moveSelection = (state: WidgetState, delta: number, total: number): WidgetState => {
	if (total <= 0) return state

	const next = (state.menu.selectedIndex + delta + total) % total
	return withMenu(state, { ...state.menu, selectedIndex: next })
}

export const visibleCommands = (commands: ReadonlyArray<MenuCommand>, state: WidgetState): ReadonlyArray<MenuCommand> =>
	filterCommands(commands, state.menu.query)

export const selectedCommand = (commands: ReadonlyArray<MenuCommand>, state: WidgetState): MenuCommand | null =>
	visibleCommands(commands, state)[state.menu.selectedIndex] ?? null
