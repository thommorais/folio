import { PHASES, isResolved, type Cycle, type Phase } from './cycle'
import { isTerminal, type Issue } from './issue'

export const nextPhase = (cycle: Cycle): Phase | undefined =>
	isResolved(cycle) ? undefined : PHASES[PHASES.indexOf(cycle.phase) + 1]

export const currentCycle = (cycles: readonly Cycle[]): Cycle | undefined =>
	cycles.reduce<Cycle | undefined>((latest, cycle) => (latest === undefined || cycle.ordinal > latest.ordinal ? cycle : latest), undefined)

export const canOpenCycle = (ticket: Issue, cycles: readonly Cycle[]): boolean => {
	const decision = ticket.wayfinder !== undefined && ticket.wayfinder !== 'map'
	const current = currentCycle(cycles)

	return !decision && !isTerminal(ticket.status) && (current === undefined || isResolved(current))
}
