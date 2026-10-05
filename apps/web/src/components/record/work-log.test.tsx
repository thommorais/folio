import { screen } from '@testing-library/react'
import type { IssueId } from '_/core/domain/issue'
import { anEntry } from '_/test/records'
import { renderPage } from '_/test/render-page'
import { describe, expect, it } from 'vitest'
import { WorkLog } from './work-log'

const issueId = 'i1' as IssueId

const logs = [
	anEntry('plain', { kind: 'log', issueId, body: 'First log.' }),
	anEntry('second', { kind: 'log', issueId, body: 'Second log.' }),
]

describe('WorkLog', () => {
	it('lists every log of the issue', async () => {
		renderPage(<WorkLog project='folio' issueId={issueId} />, { entries: logs })

		expect(await screen.findByText('First log.')).toBeDefined()
		expect(await screen.findByText('Second log.')).toBeDefined()
	})

	it('renders nothing when there are no logs', async () => {
		const { container } = renderPage(<WorkLog project='folio' issueId={issueId} />, { entries: [] })

		await new Promise(resolve => setTimeout(resolve, 20))

		expect(screen.queryByText('Work log')).toBeNull()
		expect(container.textContent).toBe('')
	})
})
