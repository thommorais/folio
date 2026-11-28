import { useEffect, useState } from 'react'
import { runNotice, runOutcome } from '@thom/folio-domain/core/domain/verify-run'
import type { VerifyRun } from '@thom/folio-domain/core/domain/verify-run'
import { Status } from '@thom/folio-domain/lib/async-status'
import { Toast } from '@journ/bloom/toast'
import { useContainer } from './container'

type RunsState =
	| { readonly status: typeof Status.Idle }
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly runs: readonly VerifyRun[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

// Go owns the run list and its 50-run cap, so a change refetches it rather
// than merging the event in here.
const useRuns = (): RunsState => {
	const { runs } = useContainer()
	const [state, setState] = useState<RunsState>(runs ? { status: Status.Loading } : { status: Status.Idle })

	useEffect(() => {
		if (!runs) return

		let generation = 0
		const load = () => {
			const current = ++generation
			void runs.list().then(result => {
				if (current !== generation) return
				setState(
					result.success
						? { status: Status.Ready, runs: result.value }
						: { status: Status.Failed, message: result.error.message },
				)
			})
		}

		load()
		const unsubscribe = runs.subscribe(load)

		return () => {
			generation++
			unsubscribe()
		}
	}, [runs])

	return state
}

const useRunNotices = () => {
	const { runs } = useContainer()

	useEffect(() => {
		if (!runs) return

		const notified = new Set<string>()

		return runs.subscribe(run => {
			const outcome = runOutcome(run)
			if (outcome === 'running' || notified.has(run.id)) return

			notified.add(run.id)
			if (outcome === 'passed') Toast.show.success(runNotice(run))
			else Toast.show.error(runNotice(run))
		})
	}, [runs])
}

export { useRunNotices, useRuns }
export type { RunsState }
