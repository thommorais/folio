import { cleanup, render, screen, within } from '@testing-library/react'
import type { SharedItem } from '@thom/folio-domain/core/domain/share'
import { afterEach, describe, expect, it } from 'vitest'
import { IssueView, PlanView } from './index'

const at = new Date('2026-09-01T10:00:00Z')

const ticket = (id: string, title: string, status: 'open' | 'done' | 'blocked' = 'open') => ({
	id,
	kind: 'ticket' as const,
	title,
	body: '',
	status,
	priority: 'medium' as const,
	tags: [],
	externalRef: '',
	updatedAt: at,
})

const plan = { id: 'p1', title: 'Migrate auth', goal: 'drop sessions', status: 'active' as const, tags: [], progress: { total: 0, done: 0 }, updatedAt: at }

afterEach(cleanup)

describe('shared page', () => {
	it('renders the tickets of a shared plan under a Tickets heading', () => {
		const item: Extract<SharedItem, { kind: 'plan' }> = {
			kind: 'plan',
			label: 'reviewer',
			plan,
			tickets: [ticket('c1', 'Add tokens', 'done'), ticket('c2', 'Wire webhooks')],
		}

		render(<PlanView item={item} />)

		const section = screen.getByRole('heading', { name: 'Tickets' }).parentElement as HTMLElement
		expect(within(section).getByText('Add tokens')).toBeDefined()
		expect(within(section).getByText('Wire webhooks')).toBeDefined()
		expect(screen.getByText('no tickets')).toBeDefined()
	})

	it('renders the child tickets of a shared ticket', () => {
		const item: Extract<SharedItem, { kind: 'issue' }> = {
			kind: 'issue',
			label: 'vendor',
			issue: ticket('t1', 'Checkout flow'),
			tickets: [ticket('c1', 'Wire webhooks')],
			plans: [],
			journal: [],
			docs: [],
		}

		render(<IssueView item={item} />)

		const section = screen.getByRole('heading', { name: 'Tickets' }).parentElement as HTMLElement
		expect(within(section).getByText('Wire webhooks')).toBeDefined()
	})

	it('omits the Tickets heading when there are none', () => {
		const item: Extract<SharedItem, { kind: 'plan' }> = { kind: 'plan', label: 'reviewer', plan, tickets: [] }

		render(<PlanView item={item} />)

		expect(screen.queryByRole('heading', { name: 'Tickets' })).toBeNull()
	})
})
