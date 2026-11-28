import { fireEvent, screen } from '@testing-library/react'
import type { IssueId } from '@thom/folio-domain/core/domain/issue'
import { anEntry, anIssue } from '@thom/folio-domain/test/records'
import { renderPage } from '@thom/folio-ui/test/render-page'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { Handoffs } from './handoffs'

const scope = { client: 'acme', domain: 'web', slug: 'folio' }

const writeText = vi.fn(async () => {})

beforeEach(() => {
	Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true })
	writeText.mockClear()
})

const entries = [
	anEntry('h1', { kind: 'handoff', issueId: 'i1' as IssueId, body: 'State: gate missing.', branch: 'feat/gate' }),
	anEntry('l1', { kind: 'log', issueId: 'i1' as IssueId, body: 'A work log.' }),
]

describe('Handoffs', () => {
	it('lists handoffs with the ticket and branch, and not logs', async () => {
		renderPage(<Handoffs scope={scope} />, {
			entries,
			issues: [anIssue('i1', { title: 'Entitlement gate' })],
		})

		expect(await screen.findByText('State: gate missing.')).toBeDefined()
		expect(await screen.findByText('Entitlement gate')).toBeDefined()
		expect(screen.getByText('feat/gate')).toBeDefined()
		expect(screen.queryByText('A work log.')).toBeNull()
	})

	it('copies the resume command for the ticket', async () => {
		renderPage(<Handoffs scope={scope} />, { entries, issues: [anIssue('i1')] })

		fireEvent.click(await screen.findByRole('button', { name: 'Copy folio resume i1' }))

		expect(writeText).toHaveBeenCalledWith('folio resume i1')
	})

	it('renders nothing when there are no handoffs', async () => {
		const { container } = renderPage(<Handoffs scope={scope} />, { entries: [entries[1]!] })

		await new Promise(resolve => setTimeout(resolve, 20))

		expect(container.textContent).toBe('')
	})
})
