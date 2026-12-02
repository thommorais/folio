import { cleanup, render, screen } from '@testing-library/react'
import { afterEach, describe, expect, it } from 'vitest'
import { TicketNote } from './ticket-note'

afterEach(cleanup)

const now = new Date('2026-12-01T12:00:00Z')

describe('TicketNote', () => {
	it('shows the note with its age, and the full time on the time element', () => {
		const at = new Date('2026-12-01T09:00:00Z')

		render(<TicketNote note='Waiting on review' at={at} now={now} />)

		expect(screen.getByText('Waiting on review')).toBeDefined()
		const time = screen.getByText('· 3h ago')
		expect(time.tagName).toBe('TIME')
		expect(time.getAttribute('dateTime')).toBe(at.toISOString())
	})

	it('names the line as a note for screen readers', () => {
		render(<TicketNote note='Waiting on review' at={undefined} now={now} />)

		expect(screen.getByText('Note:').className).toContain('sr-only')
	})

	it('shows no age when the time is unknown', () => {
		const { container } = render(<TicketNote note='Waiting on review' at={undefined} now={now} />)

		expect(container.querySelector('time')).toBeNull()
	})
})
