import { useScope } from './use-scope'

export const projectRef = (client: string, domain: string, slug: string): string =>
	slug === '' ? '' : `${client}/${domain}/${slug}`

export const useProjectRef = (slug: string): string => {
	const { client, domain } = useScope()

	return projectRef(client, domain, slug)
}
