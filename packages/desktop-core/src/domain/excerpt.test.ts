import { describe, expect, it } from 'vitest'
import { excerptOf } from './excerpt'

describe('excerptOf', () => {
	it('leaves out the title and the headings', () => {
		const body = '# Architecture\n\n## Layers\n\nThe domain has no dependencies.\nPorts declare contracts.\n\nMore.'

		expect(excerptOf('Architecture', body)).toBe('The domain has no dependencies. Ports declare contracts.')
	})

	it('leaves out a first line that repeats the title without heading marks', () => {
		expect(excerptOf('Search landed', 'Search landed\nBenchmarks are pending.')).toBe('Benchmarks are pending.')
	})

	it('reads the text without markdown marks', () => {
		expect(excerptOf('Title', '- **Next:** run `folio list`, see [the doc](/docs/a)')).toBe(
			'Next: run folio list, see the doc',
		)
	})

	it('skips code, tables and rules', () => {
		expect(excerptOf('Title', '---\n```sh\nfolio list\n```\n| a | b |\n|---|---|\n\nThe text.')).toBe('The text.')
	})

	it('keeps underscores inside names', () => {
		expect(excerptOf('Title', 'Set FOLIO_ROOT_DIR first.')).toBe('Set FOLIO_ROOT_DIR first.')
	})

	it.each(['', '# Title', 'Title'])('is empty when the body is "%s"', body => {
		expect(excerptOf('Title', body)).toBe('')
	})
})
