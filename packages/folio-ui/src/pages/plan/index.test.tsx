import { screen, within } from '@testing-library/react'
import type { PlanId } from '@thom/folio-domain/core/domain/plan'
import { aPlan, anIssue } from '@thom/folio-domain/test/records'
import { renderPage } from '@thom/folio-ui/test/render-page'
import { describe, expect, it } from 'vitest'
import { PlanBody } from './index'

const plan = aPlan('pl1', { title: 'Migrate auth' })
const inPlan = { planId: 'pl1' as PlanId }

describe('PlanBody', () => {
	it('lists the tickets in the plan, each linking to its ticket page', async () => {
		const tokens = anIssue('tokens', { ...inPlan, title: 'Add tokens', status: 'done' })
		const sessions = anIssue('sessions', { ...inPlan, title: 'Drop sessions' })
		const elsewhere = anIssue('elsewhere', { title: 'Unrelated' })

		renderPage(<PlanBody plan={plan} project='folio' />, { issues: [tokens, sessions, elsewhere] })

		const section = (await screen.findByRole('heading', { name: 'Tickets' })).parentElement as HTMLElement

		expect(within(section).getByRole('link', { name: /Add tokens/ }).getAttribute('href')).toBe('/acme/web/folio/tickets/tokens')
		expect(within(section).getByRole('link', { name: /Drop sessions/ })).toBeDefined()
		expect(screen.queryByText('Unrelated')).toBeNull()
	})

	it('reads progress from the plan tickets, leaving cancelled ones out', async () => {
		const done = anIssue('a', { ...inPlan, status: 'done' })
		const open = anIssue('b', { ...inPlan })
		const cancelled = anIssue('c', { ...inPlan, status: 'cancelled' })

		renderPage(<PlanBody plan={plan} project='folio' />, { issues: [done, open, cancelled] })

		expect(await screen.findByText('1 of 2 done')).toBeDefined()
	})

	it('shows no Tickets section for a plan without any', async () => {
		renderPage(<PlanBody plan={plan} project='folio' />)

		await screen.findByText('This plan has no goal yet.')

		expect(screen.queryByRole('heading', { name: 'Tickets' })).toBeNull()
	})
})
