export type WidgetUser = {
	readonly id: string
	readonly name: string
	readonly avatarUrl?: string
}

export const displayName = (user: WidgetUser | null | undefined, fallback = ''): string =>
	user?.name?.trim() || fallback
