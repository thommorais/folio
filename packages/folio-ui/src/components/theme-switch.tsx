import { Monitor, Moon, Sun } from 'lucide-react'
import { cn } from '@thom/libs/cn'
import { THEME, type Theme } from '@thom/folio-domain/core/ports/theme'
import { useTheme } from '@thom/folio-ui/app/use-theme'

const options = [
	{ value: THEME.LIGHT, label: 'Light', Icon: Sun },
	{ value: THEME.DARK, label: 'Dark', Icon: Moon },
	{ value: THEME.SYSTEM, label: 'System', Icon: Monitor },
] as const satisfies readonly { value: Theme; label: string; Icon: typeof Sun }[]

const ThemeSwitch = () => {
	const { theme, setTheme } = useTheme()

	return (
		<div className='border-border flex items-center border'>
			{options.map(({ value, label, Icon }) => (
				<button
					key={value}
					type='button'
					aria-label={label}
					aria-pressed={theme === value}
					onClick={() => setTheme(value)}
					className={cn(
						'flex size-6 cursor-pointer items-center justify-center text-dim transition-colors hover:text-foreground',
						theme === value && 'bg-accent text-foreground',
					)}
				>
					<Icon size={12} />
				</button>
			))}
		</div>
	)
}

export { ThemeSwitch }
