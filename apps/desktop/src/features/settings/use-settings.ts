import type { Project } from '@thom/desktop-core/domain/project'
import { err, ok } from '@thom/safe-return'
import { useOperation } from '_/app/actor/use-operation'
import { useContainer } from '_/app/container'
import { useShell } from '_/components/shell/shell-context'

type ProjectEdits = { project: Project; name: string; description: string }

const useProjectSettings = () => {
	const { projects } = useContainer()
	const shell = useShell()
	return useOperation(async ({ project, name, description }: ProjectEdits) => {
		if (!name) return err('invalid' as const)
		if (name !== project.name) {
			const renamed = await projects.rename(project.slug, name)
			if (!renamed.success) return renamed
			shell.projectChanged(renamed.data)
		}
		if (description !== project.description) {
			const described = await projects.describe(project.slug, description)
			if (!described.success) return described
			shell.projectChanged(described.data)
		}
		return ok(undefined)
	}, 'unavailable')
}

const useArchiveProject = (onArchived: () => void) => {
	const { projects } = useContainer()
	const shell = useShell()
	return useOperation(
		async (slug: string) => {
			const result = await projects.setArchived(slug, true)
			if (result.success) shell.reload()
			return result
		},
		'unavailable',
		onArchived,
	)
}

export { useProjectSettings, useArchiveProject }
