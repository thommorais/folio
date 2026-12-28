import { Button as BloomButton, type ButtonProps as BloomButtonProps } from '@journ/bloom-solid/button'
import { omit } from 'solid-js'
import { cn } from 'tailwind-variants'

type ButtonTone = 'primary' | 'outline' | 'ghost'

const TONES: Record<ButtonTone, { readonly tone: BloomButtonProps['tone']; readonly class: string }> = {
	primary: { tone: 'ghost', class: 'folio-primary bg-primary text-on-primary hover:bg-primary hover:text-on-primary hover:opacity-90 rounded-[5px] font-medium' },
	outline: { tone: 'ghost', class: 'border-edge bg-raised text-fg hover:bg-dim rounded-[5px] border' },
	ghost: { tone: 'ghost', class: 'text-fg hover:bg-dim' },
}

type ButtonProps = Omit<BloomButtonProps, 'tone' | 'size'> & { readonly tone?: ButtonTone }

const Button = (props: ButtonProps) => {
	const tone = () => TONES[props.tone ?? 'outline']

	return (
		<BloomButton
			{...omit(props, 'tone', 'class')}
			tone={tone().tone}
			class={cn(
				'h-7.5 gap-1.5 px-2.5 py-0 text-[13px]/5 font-normal sm:py-0 sm:text-[13px]/5 [&_svg]:size-3.5 sm:[&_svg]:size-3.5',
				tone().class,
				props.class,
			)}
		/>
	)
}

export { Button }
export type { ButtonProps, ButtonTone }
