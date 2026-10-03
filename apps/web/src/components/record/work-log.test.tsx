import { screen } from '@testing-library/react'
import type { CycleId } from '_/core/domain/cycle'
import type { IssueId } from '_/core/domain/issue'
import { anEntry } from '_/test/records'
import { renderPage } from '_/test/render-page'
import { describe, expect, it } from 'vitest'
import { WorkLog } from './work-log'

const issueId = 'i1' as IssueId

const logs = [
	anEntry('plain', { kind: 'log', issueId, body: 'Written outside any cycle.' }),
	anEntry('stamped', { kind: 'log', issueId, body: 'Written during cycle 1.', cycleId: 'c1' as CycleId }),
]

describe('WorkLog', () => {
	it('lists every log of the issue', async () => {
		renderPage(<WorkLog project='folio' issueId={issueId} />, { entries: logs })

		expect(await screen.findByText('Written outside any cycle.')).toBeDefined()
		expect(await screen.findByText('Written during cycle 1.')).toBeDefined()
	})

	it('leaves out logs a cycle already shows when asked', async () => {
		renderPage(<WorkLog project='folio' issueId={issueId} uncycled />, { entries: logs })

		expect(await screen.findByText('Written outside any cycle.')).toBeDefined()
		expect(screen.queryByText('Written during cycle 1.')).toBeNull()
	})

	it('renders nothing when every log is in a cycle', async () => {
		const { container } = renderPage(<WorkLog project='folio' issueId={issueId} uncycled />, { entries: [logs[1]!] })

		await new Promise(resolve => setTimeout(resolve, 20))

		expect(screen.queryByText('Work log')).toBeNull()
		expect(container.textContent).not.toContain('Written during cycle 1.')
	})
})
