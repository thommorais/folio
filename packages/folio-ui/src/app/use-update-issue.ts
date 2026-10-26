import { useCallback } from 'react'
import type { UpdateIssueInput } from '@thom/folio-domain/core/ports/issues'
import type { Result } from '@thom/folio-domain/lib/result'
import { useContainer } from './container'

const useUpdateIssue = () => {
	const { issues } = useContainer()

	return useCallback((id: string, input: UpdateIssueInput): Promise<Result<void>> => issues.update(id, input), [issues])
}

export { useUpdateIssue }
