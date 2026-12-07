import { describe, expect, it } from 'vitest'
import { createFixtureEntries } from './entries'

describe('createFixtureEntries', () => {
	it('lists the entries of one ticket', async () => {
		const result = await createFixtureEntries().forTicket('folio', 'how-dense-does-the-graph-get')

		expect(result.success && result.data.map(entry => entry.id)).toEqual(['log-real-maps', 'log-generated-maps'])
	})

	it('gives the newest records across projects with their project and ticket names', async () => {
		const result = await createFixtureEntries().recent(2)

		expect(result.success && result.data.map(record => [record.kind, record.projectName, record.ticketTitle])).toEqual([
			['log', 'folio', 'How dense does the graph get'],
			['handoff', 'Scenarios', 'Ticket with a handoff note'],
		])
	})
})
