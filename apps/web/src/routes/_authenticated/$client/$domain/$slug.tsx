import { createFileRoute, Outlet, useParams } from '@tanstack/react-router';
import { useContainer } from '_/app/container';
import { useTheme } from '_/app/use-theme';
import { ChaoticCircles } from '@journ/reckoner/chaotic-circles';
import { ProjectNav } from '_/pages/project/nav';
import { useEffect } from 'react';

const ProjectLayout = () => {
	const { lastProject } = useContainer()
	const { appearance } = useTheme()
	const { client, domain, slug } = useParams({ from: '/_authenticated/$client/$domain/$slug' })

	useEffect(() => lastProject.remember({ client, domain, slug }), [lastProject, client, domain, slug])

	return (
		<>
			<ChaoticCircles
				appearance={appearance}
				className='opacity-75 pointer-events-none fixed top-0 left-0 translate-y-[-7.5dvw] lg:translate-x-[50dvw] lg:opacity-50 lg:translate-y-[-10dvh] z-0 aspect-square h-dvw lg:h-dvh'
			/>

			<div className='relative z-10 space-y-6'>
				<ProjectNav client={client} domain={domain} slug={slug} />

				<Outlet />
			</div>
		</>
	)
}

export const Route = createFileRoute('/_authenticated/$client/$domain/$slug')({
	component: ProjectLayout,
})
