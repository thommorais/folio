import type { EntryKind } from '@thom/folio-domain/core/domain/entry'

const ENTRY_KIND_LABELS: Record<EntryKind, string> = {
	journal: 'Journal',
	doc: 'Doc',
	log: 'Log',
	resolution: 'Resolution',
	handoff: 'Handoff',
}

export { ENTRY_KIND_LABELS }
