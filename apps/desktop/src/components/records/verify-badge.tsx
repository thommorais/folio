import type { VerifyRun } from '@thom/desktop-core/domain/entry'
import { Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { cn } from 'tailwind-variants'
import { Check, X } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { TagChip } from '_/components/ui/tag-chip'

const createVerdict = (run: () => VerifyRun) => {
	const content = useIntlayer('tickets')
	const failed = () => run().failed > 0
	const count = () => (failed() ? run().failed : run().passed)
	const label = () => {
		if (count() === 1) return failed() ? content.verifyFailedOne.value : content.verifyPassedOne.value
		const many = failed() ? content.verifyFailed : content.verifyPassed
		return many({ count: String(count()) }).value
	}
	const tone = () => (failed() ? 'text-red' : 'text-mint')

	return { failed, count, label, tone }
}

const VerifyBadge = (props: { readonly run: VerifyRun }) => {
	const verdict = createVerdict(() => props.run)

	return (
		<TagChip class={cn('shrink-0', verdict.tone())} title={props.run.at.toLocaleString()}>
			{verdict.label()}
		</TagChip>
	)
}

const VerifyMark = (props: { readonly run: VerifyRun }) => {
	const verdict = createVerdict(() => props.run)

	return (
		<span
			role='img'
			aria-label={verdict.label()}
			title={`${verdict.label()} · ${props.run.at.toLocaleString()}`}
			class={cn('flex shrink-0 items-center gap-0.5 font-mono text-[11px]', verdict.tone())}
		>
			<Icon svg={verdict.failed() ? X : Check} class='size-3' />
			<Show when={verdict.failed()}>{verdict.count()}</Show>
		</span>
	)
}

export { VerifyBadge, VerifyMark }
