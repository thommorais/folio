import { useIntlayer } from 'solid-intlayer'
import { homePath } from '_/app/route-paths'

const PagePlaceholder = (props: { readonly title: string }) => {
	const content = useIntlayer('navigation')

	return (
		<section class='mx-auto flex w-full max-w-[calc(51rem+2*max(2rem,var(--shell-inset,0px)))] flex-col gap-2 px-[max(2rem,var(--shell-inset,0px))]'>
			<header class='border-line flex h-16 items-center border-b'>
				<h1 class='text-strong text-lg font-medium'>{props.title}</h1>
			</header>
			<p class='text-muted pt-4 text-[13px]'>{content.soon.value}</p>
		</section>
	)
}

const NotFoundPage = () => {
	const content = useIntlayer('navigation')

	return (
		<section class='mx-auto flex w-full max-w-[calc(51rem+2*max(2rem,var(--shell-inset,0px)))] flex-col items-start gap-2 px-[max(2rem,var(--shell-inset,0px))] pt-6'>
			<h1 class='text-strong text-lg font-medium'>{content.notFound.value}</h1>
			<p class='text-muted text-[13px]'>{content.notFoundText.value}</p>
			<a href={homePath()} class='text-fg mt-2 text-[13px] underline underline-offset-4'>
				{content.backHome.value}
			</a>
		</section>
	)
}

export { NotFoundPage, PagePlaceholder }
