import { useCallback } from 'react'
import type { CreateIssueInput } from '@thom/folio-domain/core/ports/issues'
import type { Result } from '@thom/folio-domain/lib/result'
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
