import { useCallback } from 'react'
import { useContainer } from './container'

const useRetry = () => {
	const { connection } = useContainer()

	return useCallback(() => connection.retry(), [connection])
}

export { useRetry }
