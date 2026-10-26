import type { VerifyRun } from '@thom/folio-domain/core/domain/verify-run'
import type { Result } from '@thom/folio-domain/lib/result'

type RunsPort = {
	readonly list: () => Promise<Result<readonly VerifyRun[]>>
	readonly subscribe: (changed: (run: VerifyRun) => void) => () => void
}

export type { RunsPort }
