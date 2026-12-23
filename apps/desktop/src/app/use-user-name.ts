import { useContainer } from '_/app/container'
import { useShell } from '_/components/shell/shell-context'

const useUserName = (): (() => string) => {
	const container = useContainer()
	const shell = useShell()
	const account = container.account?.current()

	return () => account?.name ?? shell.workspace().user ?? ''
}

export { useUserName }
