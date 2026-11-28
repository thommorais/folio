import { useCallback } from 'react'
import type { Result } from '@thom/folio-domain/lib/result'
import { useContainer } from './container'

const useDeleteIssue = () => {
	const { issues } = useContainer()

	return useCallback((id: string): Promise<Result<void>> => issues.remove(id), [issues])
}

export { useDeleteIssue }
