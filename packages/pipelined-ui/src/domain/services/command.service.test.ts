import { describe, expect, it } from 'vitest'
import { openMenu, setQuery } from '../value-objects/menu-state.vo'
import { createInitialState } from '../value-objects/widget-state.vo'
import { moveMenuSelection, runCommand } from './command.service'
import { WIDGET_COMMANDS } from './menu.service'

const opened = () => openMenu(createInitialState())

describe('runCommand', () => {
	it('arms thread placement and closes the menu for "comment"', () => {
		const state = runCommand(opened(), 'comment')
		expect(state.mode).toBe('arming-thread')
		expect(state.menu.isOpen).toBe(false)
		expect(state.lastTool).toBe('thread')
	})

	it('arms doc placement and remembers doc as the last tool for "doc"', () => {
		const state = runCommand(opened(), 'doc')
		expect(state.mode).toBe('arming-doc')
		expect(state.lastTool).toBe('doc')
	})

	it('opens the panel on the threads tab for "threads"', () => {
		const state = runCommand(opened(), 'threads')
		expect(state.isOpen).toBe(true)
		expect(state.activePanelTab).toBe('thread')
		expect(state.menu.isOpen).toBe(false)
	})

	it('opens the panel on the docs tab for "docs-list"', () => {
		const state = runCommand(opened(), 'docs-list')
		expect(state.isOpen).toBe(true)
		expect(state.activePanelTab).toBe('doc')
	})

	it('toggles resolved visibility and keeps the menu open for "show-resolved"', () => {
		const state = runCommand(opened(), 'show-resolved')
		expect(state.showResolved).toBe(true)
		expect(state.menu.isOpen).toBe(true)
		expect(runCommand(state, 'show-resolved').showResolved).toBe(false)
	})

	it('leaves state untouched for an unknown command', () => {
		const before = opened()
		expect(runCommand(before, 'nope')).toEqual(before)
	})

	it('disarms placement when the same tool is chosen twice', () => {
		const armed = runCommand(opened(), 'comment')
		expect(runCommand(openMenu(armed), 'comment').mode).toBe('idle')
	})
})

describe('moveMenuSelection', () => {
	it('moves within the commands matching the current query', () => {
		// The View section holds Show resolved and Preferences.
		const state = setQuery(opened(), 'view')
		expect(moveMenuSelection(state, 1).menu.selectedIndex).toBe(1)
		expect(moveMenuSelection(state, 2).menu.selectedIndex).toBe(0)
	})

	it('wraps across the full list when the query is empty', () => {
		expect(moveMenuSelection(opened(), -1).menu.selectedIndex).toBe(WIDGET_COMMANDS.length - 1)
	})
})
