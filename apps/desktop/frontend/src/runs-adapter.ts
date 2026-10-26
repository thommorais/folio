import { CHECK_STATES } from '@thom/folio-domain/core/domain/verify-run'
import type { CheckState, VerifyRun } from '@thom/folio-domain/core/domain/verify-run'
import type { RunsPort } from '@thom/folio-domain/core/ports/runs'
import { err, ok } from '@thom/folio-domain/lib/result'
import type { Run } from '../bindings/folio/desktop/internal/adapters/bridge/models'

type RunsBridge = {
	readonly list: () => Promise<readonly Run[]>
	readonly on: (listener: (run: Run) => void) => () => void
}

const isCheckState = (state: string): state is CheckState => (CHECK_STATES as readonly string[]).includes(state)

const toVerifyRun = (run: Run): VerifyRun => ({
	id: run.id,
	repo: run.repo,
	path: run.path,
	goal: run.goal,
	startedAt: new Date(run.startedAt),
	finishedAt: run.finishedAt === null ? undefined : new Date(run.finishedAt),
	checks: run.checks.map(check => ({
		...check,
		state: isCheckState(check.state) ? check.state : 'pending',
		exitCode: check.exitCode ?? undefined,
	})),
	judgments: run.judgments,
	finished: run.finished,
	failed: run.failed,
	lost: run.lost,
})

const createRunsAdapter = (bridge: RunsBridge): RunsPort => ({
	list: async () => {
		try {
			return ok((await bridge.list()).map(toVerifyRun))
		} catch (error) {
			return err(error instanceof Error ? error : new Error(String(error)))
		}
	},
	subscribe: changed => bridge.on(run => changed(toVerifyRun(run))),
})

export { createRunsAdapter }
export type { RunsBridge }
