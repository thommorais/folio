import { useCallback } from 'react'
import type { CreateIssueInput } from '_/core/ports/issues'
import type { Result } from '_/lib/result'
import { useContainer } from './container'

const useCreateIssue = () => {
	const { issues } = useContainer()

	return useCallback(
		(project: string, input: CreateIssueInput): Promise<Result<{ readonly slug: string }>> =>
			issues.create(project, input),
		[issues],
	)
}

export { useCreateIssue }
