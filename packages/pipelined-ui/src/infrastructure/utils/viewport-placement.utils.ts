export type Placement = {
	readonly horizontal: 'left' | 'right'
	readonly vertical: 'above' | 'below'
}

export type BoxSize = {
	readonly width: number
	readonly height: number
}

const MARGIN = 16

export const placeAroundPoint = (pageX: number, pageY: number, box: BoxSize): Placement => {
	const viewportLeft = window.scrollX
	const viewportTop = window.scrollY
	const viewportRight = viewportLeft + window.innerWidth
	const viewportBottom = viewportTop + window.innerHeight

	const fitsRight = pageX + box.width + MARGIN <= viewportRight
	const fitsAbove = pageY - box.height - MARGIN >= viewportTop
	const fitsBelow = pageY + box.height + MARGIN <= viewportBottom

	return {
		horizontal: fitsRight ? 'right' : 'left',
		vertical: fitsAbove || !fitsBelow ? 'above' : 'below',
	}
}

export const FLOATING_PANEL_COMPOUND_VARIANTS: Array<{
	horizontal: 'right'
	vertical: 'above' | 'below'
	class: string
}> = [
	{ horizontal: 'right', vertical: 'above', class: '-translate-y-full translate-x-5' },
	{ horizontal: 'right', vertical: 'below', class: 'translate-x-5 translate-y-5' },
]
