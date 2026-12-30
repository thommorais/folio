import { For, Show } from 'solid-js'

type AuditRow = {
	readonly label: string
	readonly at?: Date
	readonly by?: string
}

const stamp = (date: Date) => new Intl.DateTimeFormat('en-GB', { dateStyle: 'medium', timeStyle: 'short' }).format(date)

const AuditTrail = (props: { readonly rows: readonly AuditRow[] }) => (
	<dl class='flex flex-col gap-1.5 text-xs'>
		<For each={props.rows.filter(row => row.at !== undefined || row.by !== undefined)}>
			{row => (
				<div class='flex items-baseline gap-2'>
					<dt class='text-muted w-16 shrink-0'>{row.label}</dt>
					<dd class='flex min-w-0 flex-col'>
						<Show when={row.at}>
							{at => (
								<time class='text-fg font-mono text-[11px]' datetime={at().toISOString()}>
									{stamp(at())}
								</time>
							)}
						</Show>
						<Show when={row.by}>{by => <span class='text-muted truncate'>{by()}</span>}</Show>
					</dd>
				</div>
			)}
		</For>
	</dl>
)

export { AuditTrail, stamp }
export type { AuditRow }
