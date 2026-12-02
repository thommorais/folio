import { fireEvent, screen } from '@testing-library/react'
import type { NeedsYouItem, ReadMarks } from '@thom/folio-domain/core/domain/needs-you'
import { Status } from '@thom/folio-domain/lib/async-status'
import { ok } from '@thom/folio-domain/lib/result'
import type { NeedsYouState } from '@thom/folio-ui/app/use-needs-you'
import { renderPage } from '@thom/folio-ui/test/render-page'
import { describe, expect, it, vi } from 'vitest'
import { NeedsYou } from './index'

const state = vi.hoisted(() => ({ current: { status: 'loading' } as unknown }))
vi.mock('@thom/folio-ui/app/use-needs-you', () => ({ useNeedsYou: () => state.current }))

const show = (next: NeedsYouState, marks: ReadMarks = {}) => {
	state.current = next
	const readMarks = { load: vi.fn(async () => ok(marks)), save: vi.fn(async (_marks: ReadMarks) => ok(undefined)) }
	renderPage(<NeedsYou />, {}, { readMarks })
	return readMarks
}

const project = { client: 'acme', domain: 'web', slug: 'folio', name: 'Folio' }
const at = new Date()

const interview: NeedsYouItem = {
	kind: 'interview',
	key: 'interview:iv1',
	project,
	ticket: 'gate',
	title: 'Gate the release',
	preview: 'Which branch ships?',
	count: 2,
	at,
}

const handoff: NeedsYouItem = {
	kind: 'handoff',
	key: 'handoff:h1',
	project: { ...project, slug: 'bloom', name: 'Bloom' },
	ticket: 'tokens',
	title: 'Move the tokens',
	preview: 'State: half the tokens moved',
	failed: false,
	at,
}

const feedback: NeedsYouItem = {
	kind: 'feedback',
	key: 'feedback:thread:f1',
	project,
	title: 'The button is cut',
	preview: 'app.acme.test/settings',
	url: 'https://app.acme.test/settings',
	at,
}

const run: NeedsYouItem = {
	kind: 'run',
	key: 'run:r1',
	run: 'r1',
	where: 'thom/folio · apps/web',
	title: 'Add login',
	preview: 'packages/ui:test · types',
	at,
}

const review: NeedsYouItem = {
	kind: 'review',
	key: 'review:rv_a',
	review: 'rv_a',
	where: 'thom/folio',
	title: 'Gate the release',
	preview: 'Both agents signed off',
	command: "cd '/src/folio' && folio-review decide rv_a --outcome accept",
	at,
}

const rowOf = (title: string) => screen.getByText(title).closest('a')

describe('NeedsYou', () => {
	it('links an interview to its interview page and shows the open count', async () => {
		show({ status: Status.Ready, items: [interview] })

		await screen.findByText('Gate the release')

		expect(rowOf('Gate the release')?.getAttribute('href')).toBe('/acme/web/folio/interview/gate')
		expect(screen.getByText('2 open questions')).toBeTruthy()
		expect(screen.getByText('Which branch ships?')).toBeTruthy()
	})

	it('links a handoff to its ticket in its own project', async () => {
		show({ status: Status.Ready, items: [handoff] })

		await screen.findByText('Move the tokens')

		expect(rowOf('Move the tokens')?.getAttribute('href')).toBe('/acme/web/bloom/tickets/tokens')
		expect(screen.getByText('Bloom')).toBeTruthy()
	})

	it('links feedback to the feedback page of its project', async () => {
		show({ status: Status.Ready, items: [feedback] })

		await screen.findByText('The button is cut')

		expect(rowOf('The button is cut')?.getAttribute('href')).toBe('/acme/web/folio/feedback')
		expect(screen.getByText('Feedback')).toBeTruthy()
	})

	it('links a failed run to its run on the Checks page and names its repo', async () => {
		show({ status: Status.Ready, items: [run] })

		await screen.findByText('Add login')

		expect(rowOf('Add login')?.getAttribute('href')).toBe('/checks/r1')
		expect(screen.getByText('Verify')).toBeTruthy()
		expect(screen.getByText('packages/ui:test · types')).toBeTruthy()
		expect(screen.getByText('thom/folio · apps/web')).toBeTruthy()
	})

	it('says one open question in the singular', async () => {
		show({ status: Status.Ready, items: [{ ...interview, count: 1 }] })

		expect(await screen.findByText('1 open question')).toBeTruthy()
	})

	it('keeps the order it receives', async () => {
		show({ status: Status.Ready, items: [handoff, interview, feedback] })

		await screen.findByText('Move the tokens')

		const titles = screen.getAllByRole('link').map(link => link.querySelector('.truncate')?.textContent)
		expect(titles).toEqual(['Move the tokens', 'Gate the release', 'The button is cut'])
	})

	it('says nothing waits when the feed is empty', async () => {
		show({ status: Status.Ready, items: [] })

		expect(await screen.findByText('Nothing waits on you.')).toBeTruthy()
	})

	it('shows the load error', async () => {
		show({ status: Status.Failed, message: 'Failed to load the interviews: Network down.' })

		expect(await screen.findByText('Failed to load the interviews: Network down.')).toBeTruthy()
	})

	it('marks the unread rows with a dot', async () => {
		show({ status: Status.Ready, items: [interview, handoff] }, { [interview.key]: interview.at.toISOString() })

		await screen.findByText('Move the tokens')

		expect(screen.getAllByRole('img', { name: 'Unread' })).toHaveLength(1)
		expect(rowOf('Move the tokens')?.querySelector('[aria-label="Unread"]')).not.toBeNull()
		expect(rowOf('Gate the release')?.querySelector('[aria-label="Unread"]')).toBeNull()
	})

	it('saves a row as read when it is opened', async () => {
		const readMarks = show({ status: Status.Ready, items: [interview, handoff] })

		fireEvent.click(await screen.findByText('Move the tokens'))

		expect(readMarks.save).toHaveBeenCalledWith({ [handoff.key]: handoff.at.toISOString() })
	})

	it('shows a review with the command that decides it', async () => {
		show({ status: Status.Ready, items: [review] })

		await screen.findByText('Gate the release')

		expect(screen.getByText('Review')).toBeTruthy()
		expect(screen.getByText('Both agents signed off')).toBeTruthy()
		expect(screen.getByText(review.kind === 'review' ? review.command : '')).toBeTruthy()
		expect(screen.getByText('thom/folio')).toBeTruthy()
	})

	it('copies the command of a review and saves it as read when it is opened', async () => {
		const writeText = vi.fn(async (_text: string) => {})
		Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true })
		const readMarks = show({ status: Status.Ready, items: [review] })

		fireEvent.click(await screen.findByRole('button', { name: /Gate the release/ }))

		expect(writeText).toHaveBeenCalledWith(review.kind === 'review' ? review.command : '')
		expect(readMarks.save).toHaveBeenCalledWith({ [review.key]: review.at.toISOString() })
		expect(await screen.findByText('Copied the command')).toBeTruthy()
	})

	it('marks a handoff whose session could not finish', async () => {
		show({ status: Status.Ready, items: [{ ...handoff, failed: true }, interview] })

		await screen.findByText('Move the tokens')

		expect(screen.getAllByText('Failed')).toHaveLength(1)
		expect(rowOf('Move the tokens')?.textContent).toContain('Failed')
	})
})
