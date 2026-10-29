import type { OffsetRatio, PinAnchor } from '../../domain/value-objects/pin-anchor.vo'

export type ResolvedPin = {
	readonly x: number
	readonly y: number
	readonly exact: boolean
}

export type AnchorTarget = {
	readonly xpath: string
	readonly offsetRatio: OffsetRatio
}

export type AnchorPort = {
	describe: (element: Element, clientX: number, clientY: number) => AnchorTarget
	locate: (anchor: PinAnchor) => ResolvedPin | null
}
