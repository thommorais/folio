import { describe, expect, it } from 'vitest'
import { groupBySection, shortcutCommands, WIDGET_COMMANDS } from './menu.service'

describe('groupBySection', () => {
	it('groups commands under their section, preserving first-seen section order', () => {
		const grouped = groupBySection(WIDGET_COMMANDS)
		expect(grouped.map(([section]) => section)).toEqual(['Collaboration', 'View'])
		expect(grouped[0]?.[1].map(c => c.id)).toEqual(['comment', 'doc', 'threads', 'docs-list'])
	})

	it('returns nothing for an empty list', () => {
		expect(groupBySection([])).toEqual([])
	})
})

describe('WIDGET_COMMANDS', () => {
	it('has unique ids and unique shortcut keys', () => {
		expect(new Set(WIDGET_COMMANDS.map(c => c.id)).size).toBe(WIDGET_COMMANDS.length)
		expect(new Set(WIDGET_COMMANDS.map(c => c.shortcut)).size).toBe(WIDGET_COMMANDS.length)
	})
})

describe('shortcutCommands', () => {
	it('keeps only commands flagged for the shortcuts row', () => {
		expect(shortcutCommands(WIDGET_COMMANDS).every(c => c.inShortcuts)).toBe(true)
	})

	it('shows comment, docs placement, threads and preferences', () => {
		expect(shortcutCommands(WIDGET_COMMANDS).map(c => c.id)).toEqual(['comment', 'doc', 'threads', 'preferences'])
	})

	it('excludes the docs list and show resolved from the shortcuts row', () => {
		const ids = shortcutCommands(WIDGET_COMMANDS).map(c => c.id)
		expect(ids).not.toContain('docs-list')
		expect(ids).not.toContain('show-resolved')
	})

	it('still exposes those two as full menu rows', () => {
		const ids = WIDGET_COMMANDS.map(c => c.id)
		expect(ids).toContain('docs-list')
		expect(ids).toContain('show-resolved')
	})
})
