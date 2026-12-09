import { describe, expect, it } from 'vitest'
import { click, heading, linkTo, mountApp, named, text, useAppTests } from '_/test/render-app'

useAppTests()

const body = () => text(document.querySelector('main'))
const buttonWith = (label: string) =>
	[...document.querySelectorAll<HTMLButtonElement>('button')].find(button => text(button).includes(label))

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

		await click(named('Finish'))

		expect(body()).toContain('Completed')
		expect(named('Finish')).toBeUndefined()
	})

	it('explains a missing interview', async () => {
		await mountApp('/projects/folio/interviews/missing')

		expect(body()).toContain('This interview no longer exists')
	})
})
