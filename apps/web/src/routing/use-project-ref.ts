import { useScope } from './use-scope'

const projectRef = (client: string, domain: string, slug: string): string =>
	slug === '' ? '' : `${client}/${domain}/${slug}`

const useProjectRef = (slug: string): string => {
	const { client, domain } = useScope()

	return projectRef(client, domain, slug)
}

export { projectRef, useProjectRef }
