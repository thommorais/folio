import { Link } from '@tanstack/react-router'
import { ConnectionStatus } from './connection-status'
import { OpenSearchButton } from './search/open-search-button'
import { SearchModal } from './search/search-modal'
import { UserMenu } from './user-menu'
import { useRowNavigation } from '@thom/folio-ui/components/list/row-navigation'
import { useContainer } from '@thom/folio-ui/app/container'
import { useRunNotices } from '@thom/folio-ui/app/use-runs'

// Knowledge sits in the header rather than under a project, because it belongs
// to none: there is no breadcrumb that would ever lead to it.
const Header = () => {
	const { runs } = useContainer()

	return (
		<header className='border-border group flex h-[70px] items-center justify-between border-b px-4 md:px-6'>
			<OpenSearchButton />

			<div className='ml-auto flex items-center space-x-4'>
				<ConnectionStatus />
				{runs && (
					<Link
						to='/checks'
						className='text-dim hover:text-foreground text-sm transition-colors'
						activeProps={{ className: 'text-foreground' }}
					>
						Checks
					</Link>
				)}
				<Link
					to='/knowledge'
					className='text-dim hover:text-foreground text-sm transition-colors'
					activeProps={{ className: 'text-foreground' }}
				>
					Knowledge
				</Link>
				<UserMenu />
			</div>
		</header>
	)
}

const AppShell = ({ children }: { children: React.ReactNode }) => {
	useRowNavigation()
	useRunNotices()

	return (
		<div className='bg-background relative flex min-h-dvh w-full flex-col'>
			<Header />
			<main className='min-w-0 flex-1 px-4 py-8 md:px-6'>{children}</main>

			<SearchModal />
		</div>
	)
}

export { AppShell }
