import { describe, expect, it } from 'vitest'
import { markdownHref } from './href'

describe('markdownHref', () => {
	it('keeps web and mail links as external links', () => {
		expect(markdownHref('https://example.com/a?b=1')).toEqual({ href: 'https://example.com/a?b=1', external: true })
		expect(markdownHref('http://example.com')).toEqual({ href: 'http://example.com/', external: true })
		expect(markdownHref('mailto:team@example.com')).toEqual({ href: 'mailto:team@example.com', external: true })
	})

	it('turns a folio link into an app path', () => {
		expect(markdownHref('folio://projects/folio/tickets/how-dense')).toEqual({
			href: '/projects/folio/tickets/how-dense',
			external: false,
		})
	})

	it('refuses script, data, file and relative targets', () => {
		expect(markdownHref('javascript:alert(1)')).toBeUndefined()
		expect(markdownHref('JavaScript:alert(1)')).toBeUndefined()
		expect(markdownHref('data:text/html,<p>hi</p>')).toBeUndefined()
		expect(markdownHref('file:///etc/passwd')).toBeUndefined()
		expect(markdownHref('docs/plan.md')).toBeUndefined()
		expect(markdownHref('folio://projects/../../etc')).toBeUndefined()
	})
})
