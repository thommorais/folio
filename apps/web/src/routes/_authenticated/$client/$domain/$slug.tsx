import { createFileRoute, Outlet, useParams } from '@tanstack/react-router';
import { lastProject } from '_/adapters/browser/last-project';
import { BgArt } from '_/components/art/bg-art';
import { ProjectNav } from '_/pages/project/nav';
import { useEffect } from 'react';

const ProjectLayout = () => {
	const { client, domain, slug } = useParams({ from: '/_authenticated/$client/$domain/$slug' })

	useEffect(() => lastProject.remember({ client, domain, slug }), [client, domain, slug])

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
