import { createFileRoute, Outlet, useParams } from '@tanstack/react-router';
import { useContainer } from '_/app/container';
import { BgArt } from '_/components/art/bg-art';
import { ProjectNav } from '_/pages/project/nav';
import { useEffect } from 'react';

const ProjectLayout = () => {
	const { lastProject } = useContainer()
	const { client, domain, slug } = useParams({ from: '/_authenticated/$client/$domain/$slug' })

	useEffect(() => lastProject.remember({ client, domain, slug }), [lastProject, client, domain, slug])

	return (
		<>
			<BgArt />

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
