import { useMemo } from 'react'
import { useContainer } from './container'

export const useCycleActions = () => {
	const { cycles } = useContainer()

	return useMemo(
		() => ({ open: cycles.open, advance: cycles.advance, resolve: cycles.resolve }),
		[cycles],
	)
}
