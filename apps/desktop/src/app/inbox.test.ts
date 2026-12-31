import { createFixtureContainer } from './container'
import { createDerivedInbox } from './inbox'
import { err, ok } from '@thom/safe-return'
import { describe, expect, it } from 'vitest'

describe('createDerivedInbox flags', () => {
	it('lists a flag of a project with a link to its record', async () => {
		const sources = createFixtureContainer()
		const inbox = createDerivedInbox({
			...sources,
			flags: {
				list: async project =>
					ok(
						project === 'folio'
							? [
									{
										kind: 'orphan',
										record: 'session' as const,
										id: 's1',
										slug: 'demo-session',
										title: 'Demo session',
										reason: 'session attached to no ticket',
										at: new Date('2026-12-01T00:00:00Z'),
									},
								]
							: [],
					),
			},
		})

		const result = await inbox.list()

		expect(result.success && result.data.find(item => item.kind === 'flag')).toMatchObject({
			preview: 'session attached to no ticket',
			href: '/projects/folio/sessions/demo-session',
		})
	})

	it('is unavailable when the flags cannot be read', async () => {
		const inbox = createDerivedInbox({
			...createFixtureContainer(),
			flags: { list: async () => err('unavailable' as const) },
		})

		const result = await inbox.list()

		expect(result.success).toBe(false)
	})
})
