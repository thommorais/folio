import { useParams } from '@solidjs/router'
import { Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { homePath } from '_/app/route-paths'
import { useShell } from '_/components/shell/shell-context'
import { Gone } from '_/components/states/gone'
import { PageHeader, PageScroll } from '_/features/project/page-header'
import { ArchiveSettings } from './archive-settings'
import { GeneralSettings } from './general-settings'
import { SyncSettings } from './sync-settings'

const SettingsPage = () => {
	const content = useIntlayer('settings')
	const params = useParams<{ readonly project: string }>()
	const shell = useShell()
	const project = () => shell.projects().find(item => item.slug === params.project)
	return (
		<Show
			keyed
			when={project()?.slug}
			fallback={
				<Gone
					title={content.goneTitle.value}
					detail={content.goneDetail.value}
					backLabel={content.backHome.value}
					backHref={homePath()}
				/>
			}
		>
			{slug => (
				<div class='flex h-full flex-col'>
					<PageHeader title={project()!.name} hint={content.title.value} />
					<PageScroll class='max-w-190 pt-6'>
						<GeneralSettings project={project()!} />
						<SyncSettings />
						<ArchiveSettings slug={slug} />
					</PageScroll>
				</div>
			)}
		</Show>
	)
}

export { SettingsPage }
