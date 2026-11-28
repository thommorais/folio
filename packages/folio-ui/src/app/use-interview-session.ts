import { useCallback, useEffect, useState } from 'react'
import type { InterviewSession } from '@thom/folio-domain/core/ports/interview-session'
import { useContainer } from './container'
import {
	isPending,
	stagedCount,
	toActions,
	type Interview,
	type SendAction,
	type StagedMap,
} from '@thom/folio-domain/core/domain/interview'

const useInterviewSession = (interview: Interview) => {
	const { interviews, interviewSession } = useContainer()
	const { id, issueId, handled, questions } = interview
	const [stored, setStored] = useState<InterviewSession>(() => interviewSession.read(id))
	const [sending, setSending] = useState(false)
	const [error, setError] = useState<string | undefined>(undefined)

	useEffect(() => {
		setStored(interviewSession.read(id))
	}, [id])

	useEffect(() => {
		interviewSession.write(id, stored)
	}, [id, interviewSession, stored])

	const setStaged = useCallback((change: (map: StagedMap) => StagedMap) => {
		setStored(current => ({ ...current, staged: change(current.staged) }))
	}, [])

	const setDraft = useCallback((q: string, field: 'text' | 'thread', value: string) => {
		setStored(current => ({
			...current,
			drafts: { ...current.drafts, [q]: { ...current.drafts[q], [field]: value } },
		}))
	}, [])

	const pending = isPending(stored.sent, handled) ? stored.sent : undefined
	const staged = stored.staged

	const send = useCallback(
		async (finish: boolean) => {
			const actions: SendAction[] = toActions(
				staged,
				questions.map(question => question.id),
			)

			if (finish) actions.push({ type: 'finish' })
			if (actions.length === 0 || sending) return

			setSending(true)
			setError(undefined)

			const result = await interviews.send(issueId, actions)

			setSending(false)

			if (!result.success) {
				setError(result.error.message)
				return
			}

			setStored(current => ({ ...current, staged: {}, sent: result.value }))
		},
		[interviews, issueId, questions, sending, staged],
	)

	return {
		staged,
		drafts: stored.drafts,
		pending,
		sending,
		error,
		count: stagedCount(staged),
		setStaged,
		setDraft,
		send,
	}
}

export { useInterviewSession }
