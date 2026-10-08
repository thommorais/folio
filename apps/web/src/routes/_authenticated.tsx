import { createFileRoute, Outlet } from '@tanstack/react-router'
import { useEffect } from 'react'
import { useContainer } from '_/app/container'
import { AppShell } from '_/components/app-shell'
import { SignedIn } from '_/components/signed-in'

const AuthenticatedLayout = () => {
	const { lastProject } = useContainer()

	useEffect(() => lastProject.settle(), [lastProject])

	return (
		<SignedIn>
			<AppShell>
				<Outlet />
			</AppShell>
		</SignedIn>
	)
}

export const Route = createFileRoute('/_authenticated')({
	component: AuthenticatedLayout,
})
