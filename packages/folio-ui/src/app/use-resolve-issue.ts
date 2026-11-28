import { useCallback } from 'react'
import type { ResolveIssueInput } from '@thom/folio-domain/core/ports/issues'
import type { Result } from '@thom/folio-domain/lib/result'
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
