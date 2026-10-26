import { useCallback } from 'react'
import type { IssueStatus } from '@thom/folio-domain/core/domain/issue'
import type { Result } from '@thom/folio-domain/lib/result'
import { useContainer } from './container'

const useSetIssueStatus = () => {
	const { issues } = useContainer()

	return useCallback((id: string, status: IssueStatus): Promise<Result<void>> => issues.setStatus(id, status), [issues])
}

export { useSetIssueStatus }
