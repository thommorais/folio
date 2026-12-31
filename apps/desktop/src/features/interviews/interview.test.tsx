import { createFixtureInterviews, DEMO_INTERVIEWS } from '@thom/adapter-desktop-fixtures/interviews'
import type { Interview } from '@thom/desktop-core/domain/interview'
import { describe, expect, it } from 'vitest'
import { alert, click, heading, linkTo, mountApp, named, settle, text, type, useAppTests } from '_/test/render-app'

useAppTests()

const body = () => text(document.querySelector('main'))
const buttonWith = (label: string) =>
	[...document.querySelectorAll<HTMLButtonElement>('button')].find(button => text(button).includes(label))
const answerField = () => document.querySelector<HTMLTextAreaElement>('textarea[placeholder^="The answer"]')
const docField = () => document.querySelector<HTMLTextAreaElement>('textarea[placeholder^="Markdown"]')
const settled = (): Interview => ({
	...DEMO_INTERVIEWS[0]!,
	questions: DEMO_INTERVIEWS[0]!.questions.map(question =>
		question.status === 'open' ? { ...question, status: 'skipped' } : question,
	),
})

describe('Interviews', () => {
	it('lists the interviews of the project', async () => {
		await mountApp('/projects/folio/interviews')

		expect(heading()).toBe('Interviews')
		expect(body()).toContain('How dense does the graph get')
		expect(body()).toContain('Active')
	})

	it('opens the room with the first open question', async () => {
		const { history } = await mountApp('/projects/folio/interviews')

		await click(linkTo('/projects/folio/interviews/how-dense'))

		expect(history.get()).toBe('/projects/folio/interviews/how-dense')
		expect(body()).toContain('How dense does the graph get')
		expect(body()).toContain('Where should the map live?')
		expect(body()).toContain('1 of 3 settled')
	})

	it('answers a question by option and settles it', async () => {
		await mountApp('/projects/folio/interviews/how-dense')

		await click(buttonWith('Where should the map live?'))
		await click(buttonWith('A tab on the ticket'))
		await click(named('Send answer'))

		expect(body()).toContain('2 of 3 settled')
		expect(body()).toContain('A tab on the ticket')
	})

	it('skips a question', async () => {
		await mountApp('/projects/folio/interviews/how-dense')

		await click(buttonWith('What counts as out of scope?'))
		await click(named('Skip'))

		expect(body()).toContain('2 of 3 settled')
	})

	it('finishes the interview', async () => {
		await mountApp('/projects/folio/interviews/how-dense')

		for (const question of ['Where should the map live?', 'What counts as out of scope?']) {
			await click(buttonWith(question))
			await click(named('Skip'))
		}
		await click(named('Finish'))
		await type(answerField(), 'Keep the hand-rolled pass')
		await type(docField(), '# Design')
		await click(named('Finish'))

		expect(body()).toContain('Completed')
		expect(named('Finish')).toBeUndefined()
	})

	it('links to the ticket and the proposed decisions after it finishes', async () => {
		await mountApp('/projects/folio/interviews/how-dense', { interviews: createFixtureInterviews([settled()]) })

		await click(named('Finish'))
		expect(body()).toContain('Durable questions answered: 1.')
		await type(answerField(), 'Keep the hand-rolled pass')
		await type(docField(), '# Design')
		await click(named('Finish'))

		expect(text(document.querySelector('main [role="status"]'))).toContain('Decisions proposed: 1.')
		expect(linkTo('/projects/folio/tickets/how-dense-does-the-graph-get')).not.toBeNull()
		expect(named('Open decisions')).toBeDefined()
	})

	it('does not finish while a question is open', async () => {
		await mountApp('/projects/folio/interviews/how-dense')

		await click(named('Finish'))

		expect(body()).toContain('Still open: 2.')
		expect((named('Finish') as HTMLButtonElement).disabled).toBe(true)
		await click(named('Cancel'))
		expect(answerField()).toBeNull()
	})

	it('needs both the answer and the document', async () => {
		await mountApp('/projects/folio/interviews/how-dense', { interviews: createFixtureInterviews([settled()]) })

		await click(named('Finish'))
		await type(answerField(), 'Keep the hand-rolled pass')
		await click(named('Finish'))

		expect(text(alert())).toBe('Write the final answer and the design document.')
		expect(body()).toContain('Active')
	})

	it('only closes an interview that has no ticket', async () => {
		const { ticketId: _, ...interview } = settled()
		await mountApp('/projects/folio/interviews/how-dense', { interviews: createFixtureInterviews([interview]) })

		await click(named('Finish'))

		expect(answerField()).toBeNull()
		expect(body()).toContain('Completed')
	})

	it('says that the answers are saved when every question is settled', async () => {
		await mountApp('/projects/folio/interviews/how-dense')

		expect(body()).not.toContain('Every question is settled')
		for (const question of ['Where should the map live?', 'What counts as out of scope?']) {
			await click(buttonWith(question))
			await click(named('Skip'))
		}

		expect(text(document.querySelector('main [role="status"]'))).toContain('Your answers are saved.')
		await click(named('Finish'))
		expect(body()).not.toContain('Every question is settled')
	})

	it('finishes the interview of a work ticket without text and keeps the ticket open', async () => {
		await mountApp('/projects/folio/interviews/graph-scope')

		await click(named('Finish'))
		expect(body()).toContain('The ticket stays open.')
		expect(answerField()).toBeNull()
		expect(docField()).toBeNull()
		await click(named('Finish'))

		expect(body()).toContain('Completed')
		expect(text(document.querySelector('main [role="status"]'))).toContain(
			'The interview is finished and the ticket stays open. Decisions proposed: 1.',
		)
		expect(linkTo('/projects/folio/tickets/plan-the-graph-view')).not.toBeNull()
	})

	it('shows the finish panel below the questions', async () => {
		await mountApp('/projects/folio/interviews/graph-scope')

		await click(named('Finish'))

		const panel = document.querySelector('main section[aria-label="Finish this interview"]')
		const questions = document.querySelector('main nav[aria-label="Interviews"]')
		expect(questions!.compareDocumentPosition(panel!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
	})

	it('keeps the typed answer when the window regains focus', async () => {
		await mountApp('/projects/folio/interviews/how-dense', { interviews: createFixtureInterviews([settled()]) })
		await click(named('Finish'))
		await type(answerField(), 'Keep the hand-rolled pass')

		window.dispatchEvent(new Event('focus'))
		await settle()

		expect(answerField()?.value).toBe('Keep the hand-rolled pass')
	})

	it('selects the first open question when the room opens', async () => {
		await mountApp('/projects/folio/interviews/how-dense')

		expect(body()).toContain('Round 1 · question 2')
		expect(named('Send answer')).toBeDefined()
	})

	it('says so when the interview has no questions', async () => {
		const interview = { ...settled(), questions: [] }
		await mountApp('/projects/folio/interviews/how-dense', { interviews: createFixtureInterviews([interview]) })

		expect(body()).toContain('This interview has no questions yet.')
	})

	it('starts each question with an empty answer', async () => {
		await mountApp('/projects/folio/interviews/how-dense')
		const field = () => document.querySelector<HTMLTextAreaElement>('textarea[placeholder^="Answer in"]')
		await type(field(), 'A draft for question two')

		await click(buttonWith('What counts as out of scope?'))

		expect(field()?.value).toBe('')
	})

	it('offers no answer controls on a settled question or a closed interview', async () => {
		await mountApp('/projects/folio/interviews/how-dense')
		await click(buttonWith('Does the map need a layout library?'))
		expect(named('Send answer')).toBeUndefined()
		expect(named('Skip')).toBeUndefined()

		document.body.innerHTML = ''
		const closed: Interview = { ...DEMO_INTERVIEWS[0]!, status: 'completed' }
		await mountApp('/projects/folio/interviews/how-dense', { interviews: createFixtureInterviews([closed]) })
		expect(body()).toContain('Where should the map live?')
		expect(named('Send answer')).toBeUndefined()
	})

	it('explains a missing interview', async () => {
		await mountApp('/projects/folio/interviews/missing')

		expect(body()).toContain('This interview no longer exists')
	})
})
