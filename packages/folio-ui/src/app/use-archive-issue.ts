import { useCallback } from 'react'
import type { Result } from '@thom/folio-domain/lib/result'
import { useContainer } from './container'

const useArchiveIssue = () => {
	const { issues } = useContainer()

	return useCallback(
		(id: string, archived: boolean): Promise<Result<void>> => issues.setArchived(id, archived),
		[issues],
	)
}

export { useArchiveIssue }
