import { useNavigate } from '@tanstack/react-router'
import { Avatar } from '@journ/bloom/avatar'
import { DropdownMenu } from '@journ/bloom/dropdown-menu'
import { initialsOf } from '@thom/folio-domain/core/domain/session'
import { useCurrentUser, useSignOut } from '@thom/folio-ui/app/use-session'
import { ThemeSwitch } from './theme-switch'

const UserMenu = () => {
	const user = useCurrentUser()
	const signOut = useSignOut()
	const navigate = useNavigate()

	if (!user) return null

	const onSignOut = () => {
		signOut()
		void navigate({ to: '/login', replace: true })
	}

	return (
		<DropdownMenu.Root>
			<DropdownMenu.Trigger className='cursor-pointer' aria-label='Account menu'>
				<Avatar.Root className='size-8'>
					{user.avatarUrl && <Avatar.Image src={user.avatarUrl} alt={user.name} />}
					<Avatar.Fallback>{initialsOf(user)}</Avatar.Fallback>
				</Avatar.Root>
			</DropdownMenu.Trigger>

			<DropdownMenu.Content align='end' sideOffset={6} className='w-[240px]'>
				<div className='flex flex-col px-3 py-2'>
					<span className='text-foreground truncate text-xs'>{user.name || user.email}</span>
					<span className='text-dimmer truncate text-xs'>{user.email}</span>
				</div>

				<DropdownMenu.Separator />

				<div className='flex items-center justify-between px-3 py-1.5'>
					<span className='text-xs'>Theme</span>
					<ThemeSwitch />
				</div>

				<DropdownMenu.Separator />

				<DropdownMenu.Item onSelect={onSignOut} className='text-xs'>
					Sign out
				</DropdownMenu.Item>
			</DropdownMenu.Content>
		</DropdownMenu.Root>
	)
}

export { UserMenu }
