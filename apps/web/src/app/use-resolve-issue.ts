import { useCallback } from 'react'
import type { ResolveIssueInput } from '_/core/ports/issues'
import type { Result } from '_/lib/result'
import { useContainer } from './container'

const useResolveIssue = () => {
	const { issues } = useContainer()

	return useCallback(
		(projectId: string, id: string, input: ResolveIssueInput): Promise<Result<void>> =>
			issues.resolve(projectId, id, input),
		[issues],
	)
}

export { useResolveIssue }
