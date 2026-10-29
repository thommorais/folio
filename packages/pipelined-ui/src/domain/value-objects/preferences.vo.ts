import type { WidgetState } from './widget-state.vo'

export const WIDGET_POSITIONS = [
	'top-left',
	'top-right',
	'center-left',
	'center-right',
	'bottom-left',
	'bottom-right',
] as const

export type WidgetPosition = (typeof WIDGET_POSITIONS)[number]

export type Preferences = {
	readonly position: WidgetPosition
}

export const createInitialPreferences = (): Preferences => ({ position: 'bottom-right' })

export const isWidgetPosition = (value: unknown): value is WidgetPosition =>
	typeof value === 'string' && WIDGET_POSITIONS.includes(value as WidgetPosition)

export const parsePosition = (value: unknown, fallback: WidgetPosition): WidgetPosition =>
	isWidgetPosition(value) ? value : fallback

export const setPosition = (state: WidgetState, position: WidgetPosition): WidgetState => ({
	...state,
	preferences: { ...state.preferences, position },
})

export const positionClass = (position: WidgetPosition): string => `dock-${position}`
