import { describe, expect, it } from 'vitest'
import {
	closeMenu,
	filterCommands,
	moveSelection,
	openMenu,
	selectedCommand,
	setQuery,
	visibleCommands,
} from './menu-state.vo'
import { createInitialState } from './widget-state.vo'

const commands = [
	{ id: 'comment', label: 'Comment', section: 'Collaboration', shortcut: 'C', icon: 'chat', inShortcuts: true },
	{ id: 'doc', label: 'Docs', section: 'Collaboration', shortcut: 'D', icon: 'doc', inShortcuts: true },
	{ id: 'threads', label: 'Threads', section: 'Collaboration', shortcut: 'T', icon: 'chat', inShortcuts: true },
	{ id: 'resolved', label: 'Show resolved', section: 'View', shortcut: 'R', icon: 'check', inShortcuts: false },
] as const

describe('menu open/close', () => {
	it('opens with an empty query and the first item selected', () => {
		const state = openMenu(createInitialState())
		expect(state.menu.isOpen).toBe(true)
		expect(state.menu.query).toBe('')
		expect(state.menu.selectedIndex).toBe(0)
	})

	it('closes and resets the query', () => {
		const state = closeMenu(setQuery(openMenu(createInitialState()), 'doc'))
		expect(state.menu.isOpen).toBe(false)
		expect(state.menu.query).toBe('')
	})

	it('closing the menu leaves placement mode untouched', () => {
		const armed = { ...openMenu(createInitialState()), mode: 'arming-thread' as const }
		expect(closeMenu(armed).mode).toBe('arming-thread')
	})
})

describe('filterCommands', () => {
	it('returns every command for an empty query', () => {
		expect(filterCommands(commands, '')).toHaveLength(4)
	})

	it('matches case-insensitively on a substring of the label', () => {
		expect(filterCommands(commands, 'DOC').map(c => c.id)).toEqual(['doc'])
	})

	it('matches on the section name too', () => {
		expect(filterCommands(commands, 'view').map(c => c.id)).toEqual(['resolved'])
	})

	it('ignores surrounding whitespace', () => {
		expect(filterCommands(commands, '  comment  ').map(c => c.id)).toEqual(['comment'])
	})

	it('returns nothing when there is no match', () => {
		expect(filterCommands(commands, 'zzz')).toEqual([])
	})
})

describe('setQuery', () => {
	it('stores the query and resets the selection to the top', () => {
		const state = moveSelection(openMenu(createInitialState()), 1, 4)
		const queried = setQuery(state, 'doc')
		expect(queried.menu.query).toBe('doc')
		expect(queried.menu.selectedIndex).toBe(0)
	})
})

describe('moveSelection', () => {
	it('moves down through the list', () => {
		expect(moveSelection(openMenu(createInitialState()), 1, 4).menu.selectedIndex).toBe(1)
	})

	it('wraps from the last item back to the first', () => {
		const state = moveSelection(
			moveSelection(moveSelection(moveSelection(openMenu(createInitialState()), 1, 4), 1, 4), 1, 4),
			1,
			4,
		)
		expect(state.menu.selectedIndex).toBe(0)
	})

	it('wraps backwards from the first item to the last', () => {
		expect(moveSelection(openMenu(createInitialState()), -1, 4).menu.selectedIndex).toBe(3)
	})

	it('is a no-op when there are no visible commands', () => {
		expect(moveSelection(openMenu(createInitialState()), 1, 0).menu.selectedIndex).toBe(0)
	})
})

describe('visibleCommands and selectedCommand', () => {
	it('resolves the highlighted command against the filtered list', () => {
		const state = setQuery(openMenu(createInitialState()), 'collaboration')
		const visible = visibleCommands(commands, state)
		expect(visible).toHaveLength(3)
		expect(selectedCommand(commands, moveSelection(state, 1, 3))?.id).toBe('doc')
	})

	it('returns null when the filter matches nothing', () => {
		const state = setQuery(openMenu(createInitialState()), 'zzz')
		expect(selectedCommand(commands, state)).toBeNull()
	})
})
