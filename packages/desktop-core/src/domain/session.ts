type SessionStatus = 'live' | 'ended' | 'incomplete'

type CaptureLevel = 'live' | 'imported' | 'handoff' | 'none' | 'unknown'

type Session = {
	readonly id: string
	readonly sourceId: string
	readonly agent: string
	readonly title: string
	readonly ticket: string | undefined
	readonly branch: string
	readonly model: string
	readonly startedAt: Date
	readonly endedAt: Date | undefined
	readonly status: SessionStatus
	readonly eventCount: number
	readonly capture: CaptureLevel
}

type SessionEvent = {
	readonly seq: number
	readonly kind: string
	readonly actor: string
	readonly at: Date
	readonly payload: Record<string, unknown>
	readonly sidechain: boolean
}

type SessionDetail = {
	readonly session: Session
	readonly events: readonly SessionEvent[]
}

type RowType = 'message' | 'thinking' | 'call' | 'result' | 'file' | 'snapshot'

type TimelineRow = {
	readonly seq: number
	readonly type: RowType
	readonly at: Date
	readonly label: string
	readonly text: string
	readonly failed: boolean
}

type TimelineGroup = {
	readonly sidechain: boolean
	readonly rows: readonly TimelineRow[]
}

const text = (value: unknown): string => (typeof value === 'string' ? value : '')

const lines = (value: unknown): string =>
	Array.isArray(value)
		? value
				.map(line => text(line).trim())
				.filter(line => line !== '')
				.join('\n')
		: ''

const contentOf = (event: SessionEvent): Pick<TimelineRow, 'type' | 'label' | 'text'> | undefined => {
	const { payload } = event
	switch (event.kind) {
		case 'message':
			return { type: 'message', label: text(payload.role), text: text(payload.text) }
		case 'thinking':
			return { type: 'thinking', label: '', text: text(payload.text) }
		case 'tool.call':
			return { type: 'call', label: text(payload.name), text: text(payload.input) }
		case 'tool.result':
			return { type: 'result', label: '', text: text(payload.output) }
		case 'file.change':
			return { type: 'file', label: text(payload.op), text: text(payload.path) }
		case 'snapshot':
			return { type: 'snapshot', label: '', text: lines(payload.files) }
		default:
			return undefined
	}
}

const positionOf = (event: SessionEvent): number =>
	event.kind === 'snapshot' && typeof event.payload.turn_seq === 'number' ? event.payload.turn_seq + 0.5 : event.seq

const timelineOf = (events: readonly SessionEvent[]): readonly TimelineGroup[] => {
	const groups: { sidechain: boolean; rows: TimelineRow[] }[] = []
	for (const event of [...events].sort((left, right) => positionOf(left) - positionOf(right))) {
		const content = contentOf(event)
		if (content === undefined) continue
		const row = { ...content, seq: event.seq, at: event.at, failed: event.payload.ok === false }
		const last = groups.at(-1)
		if (last?.sidechain === event.sidechain) last.rows.push(row)
		else groups.push({ sidechain: event.sidechain, rows: [row] })
	}
	return groups
}

const durationOf = (start: Date, end: Date | undefined, now: Date): string => {
	const seconds = Math.max(0, Math.round(((end ?? now).getTime() - start.getTime()) / 1000))
	if (seconds < 60) return `${seconds}s`
	const minutes = Math.floor(seconds / 60)
	if (minutes < 60) return `${minutes}m`
	return `${Math.floor(minutes / 60)}h ${minutes % 60}m`
}

export { durationOf, timelineOf }
export type { CaptureLevel, RowType, Session, SessionDetail, SessionEvent, SessionStatus, TimelineGroup, TimelineRow }
