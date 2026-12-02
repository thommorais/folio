import type { Result } from '@thom/folio-domain/lib/result'
import type { NeedsYouSources, ReadMarks } from '../domain/needs-you'

type NeedsYouPort = {
	readonly list: () => Promise<Result<NeedsYouSources>>
}

type ReadMarksPort = {
	readonly load: () => Promise<Result<ReadMarks>>
	readonly save: (marks: ReadMarks) => Promise<Result<void>>
}

type BadgePort = {
	readonly show: (count: number) => Promise<Result<void>>
}

export type { BadgePort, NeedsYouPort, ReadMarksPort }
