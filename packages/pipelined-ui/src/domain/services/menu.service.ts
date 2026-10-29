import type { MenuCommand } from '../value-objects/menu-state.vo'

export const WIDGET_COMMANDS: ReadonlyArray<MenuCommand> = [
	{
		id: 'comment',
		label: 'Comment',
		section: 'Collaboration',
		shortcut: 'C',
		icon: 'chat',
		inShortcuts: true,
	},
	{
		id: 'doc',
		label: 'Documentation',
		section: 'Collaboration',
		shortcut: 'D',
		icon: 'doc',
		inShortcuts: true,
	},
	{
		id: 'threads',
		label: 'Threads',
		section: 'Collaboration',
		shortcut: 'T',
		icon: 'inbox',
		inShortcuts: true,
	},
	{
		id: 'docs-list',
		label: 'Docs',
		section: 'Collaboration',
		shortcut: 'O',
		icon: 'library',
		inShortcuts: false,
	},
	{
		id: 'show-resolved',
		label: 'Show resolved',
		section: 'View',
		shortcut: 'R',
		icon: 'check',
		inShortcuts: false,
	},
	{
		id: 'preferences',
		label: 'Preferences',
		section: 'View',
		shortcut: 'P',
		icon: 'gear',
		inShortcuts: true,
	},
]

export const groupBySection = (
	commands: ReadonlyArray<MenuCommand>,
): ReadonlyArray<readonly [string, ReadonlyArray<MenuCommand>]> => {
	const sections: string[] = []
	const grouped = new Map<string, MenuCommand[]>()

	for (const command of commands) {
		const existing = grouped.get(command.section)
		if (existing) {
			existing.push(command)
			continue
		}
		sections.push(command.section)
		grouped.set(command.section, [command])
	}

	return sections.map(section => [section, grouped.get(section) ?? []] as const)
}

export const shortcutCommands = (commands: ReadonlyArray<MenuCommand>): ReadonlyArray<MenuCommand> =>
	commands.filter(command => command.inShortcuts)
