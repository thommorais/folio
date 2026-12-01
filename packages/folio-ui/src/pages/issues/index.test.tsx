import { screen } from '@testing-library/react'
import { anIssue } from '@thom/folio-domain/test/records'
import { renderPage } from '@thom/folio-ui/test/render-page'
import { NuqsTestingAdapter } from 'nuqs/adapters/testing'
import { describe, expect, it } from 'vitest'
import { Issues } from './index'

const page = (
	<NuqsTestingAdapter>
		<Issues emptyLabel='No tickets' />
	</NuqsTestingAdapter>
)

describe('Issues', () => {
	it('shows the note above the body preview of a ticket', async () => {
		const ticket = anIssue('gate', {
			title: 'Gate',
			body: 'The body of the gate',
			note: 'Waiting on review',
			noteAt: new Date(),
		})

		renderPage(page, { issues: [ticket] })

		const note = await screen.findByText('Waiting on review')
		const body = screen.getByText('The body of the gate')
		expect(note.compareDocumentPosition(body) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
	})

	it('shows no note line for a ticket without a note', async () => {
		renderPage(page, { issues: [anIssue('plain', { title: 'Plain' })] })

		await screen.findByText('Plain')

		expect(screen.queryByText('Note:')).toBeNull()
	})
})
