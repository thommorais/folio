type TickerClock = {
	readonly banked: number
	readonly runningSince: number | undefined
}

const restartClock = (paused: boolean, now: number): TickerClock => ({
	banked: 0,
	runningSince: paused ? undefined : now,
})

const pauseClock = (clock: TickerClock, now: number): TickerClock =>
	clock.runningSince === undefined ? clock : { banked: clock.banked + now - clock.runningSince, runningSince: undefined }

const resumeClock = (clock: TickerClock, now: number): TickerClock =>
	clock.runningSince === undefined ? { ...clock, runningSince: now } : clock

const elapsedOn = (clock: TickerClock, now: number): number =>
	clock.banked + (clock.runningSince === undefined ? 0 : now - clock.runningSince)

export { elapsedOn, pauseClock, restartClock, resumeClock }
export type { TickerClock }
