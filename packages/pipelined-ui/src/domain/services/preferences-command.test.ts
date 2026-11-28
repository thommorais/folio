import { describe, expect, it } from 'vitest'
import { openMenu } from '../value-objects/menu-state.vo'
import { createInitialState } from '../value-objects/widget-state.vo'
import { runCommand } from './command.service'

describe('preferences command', () => {
	it('opens the panel on the preferences tab', () => {
		const state = runCommand(openMenu(createInitialState()), 'preferences')
		expect(state.isOpen).toBe(true)
		expect(state.activePanelTab).toBe('preferences')
	})

	it('closes the menu so the panel is visible', () => {
		expect(runCommand(openMenu(createInitialState()), 'preferences').menu.isOpen).toBe(false)
	})

	it('cancels any placement in flight', () => {
		const armed = { ...openMenu(createInitialState()), mode: 'arming-thread' as const }
		expect(runCommand(armed, 'preferences').mode).toBe('idle')
	})
})
