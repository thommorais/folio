import { DropdownMenu as BloomDropdownMenu } from '@journ/bloom/dropdown-menu'
import { floatingItem, floatingSurface } from '@journ/bloom/lib/overlay'
import * as RadixMenu from '@radix-ui/react-dropdown-menu'
import { cn } from '@thom/libs/cn'
import { ChevronRight } from 'lucide-react'
import type { ComponentPropsWithRef } from 'react'

const SubTrigger = ({ className, children, ...props }: ComponentPropsWithRef<typeof RadixMenu.SubTrigger>) => (
	<RadixMenu.SubTrigger {...props} className={cn(floatingItem, 'data-[state=open]:bg-current/8', className)}>
		{children}
		<ChevronRight className='ml-auto' />
	</RadixMenu.SubTrigger>
)

const SubContent = ({ className, ...props }: ComponentPropsWithRef<typeof RadixMenu.SubContent>) => (
	<RadixMenu.Portal>
		<RadixMenu.SubContent {...props} className={cn(floatingSurface, className)} />
	</RadixMenu.Portal>
)

const CheckboxItem = ({ className, children, ...props }: ComponentPropsWithRef<typeof RadixMenu.CheckboxItem>) => (
	<RadixMenu.CheckboxItem {...props} className={cn(floatingItem, className)}>
		{children}
		<BloomDropdownMenu.ItemIndicator />
	</RadixMenu.CheckboxItem>
)

const DropdownMenu = { ...BloomDropdownMenu, Sub: RadixMenu.Sub, SubTrigger, SubContent, CheckboxItem }

export { DropdownMenu }
