import { Sheet as BloomSheet, type SheetContentProps } from '@journ/bloom/sheet'
import { cn } from '@thom/libs/cn'
import type { ComponentPropsWithRef } from 'react'

type ContentProps = SheetContentProps & { readonly title: string }

// Opening must not pull focus out of the list the sheet was opened from.
const Content = ({ title, children, ...props }: ContentProps) => (
	<BloomSheet.Content onOpenAutoFocus={event => event.preventDefault()} {...props}>
		<BloomSheet.Title className='sr-only'>{title}</BloomSheet.Title>
		{children}
	</BloomSheet.Content>
)

const Header = ({ className, ...props }: ComponentPropsWithRef<'div'>) => (
	<div {...props} className={cn('flex flex-col space-y-2', className)} />
)

const Sheet = { ...BloomSheet, Content, Header }

export { Sheet }
