export type OffsetRatio = {
	readonly x: number
	readonly y: number
}

export type PinAnchor = {
	readonly xpath: string
	readonly offsetRatio: OffsetRatio
	readonly page: string
}

const clampRatio = (value: number): number => (Number.isFinite(value) ? Math.min(1, Math.max(0, value)) : 0.5)

export const createPinAnchor = (xpath: string, offsetRatio: OffsetRatio, page: string): PinAnchor => ({
	xpath,
	offsetRatio: {
		x: clampRatio(offsetRatio.x),
		y: clampRatio(offsetRatio.y),
	},
	page,
})

export const isSamePage = (anchor: PinAnchor, page: string): boolean => anchor.page === page
