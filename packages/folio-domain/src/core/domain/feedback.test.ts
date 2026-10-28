import { describe, expect, it } from 'vitest'
import { FEEDBACK_KIND, FEEDBACK_STATUS, type FeedbackItem, feedbackUrl, groupFeedbackByPage } from './feedback'

const item = (id: string, page: string, at: number, host = 'app.acme.test'): FeedbackItem => ({
	kind: FEEDBACK_KIND.THREAD,
	id,
	host,
	page,
	status: FEEDBACK_STATUS.OPEN,
	issueId: undefined,
	author: undefined,
	createdAt: new Date(at),
	summary: id,
	messages: [],
	corrections: [],
})

describe('feedbackUrl', () => {
	it('links a public host over https', () => {
		expect(feedbackUrl('app.acme.test', '/settings')).toBe('https://app.acme.test/settings')
	})

	it('links a local host over http', () => {
		expect(feedbackUrl('localhost', '/')).toBe('http://localhost/')
		expect(feedbackUrl('127.0.0.1', '/a')).toBe('http://127.0.0.1/a')
		expect(feedbackUrl('::1', '/a')).toBe('http://::1/a')
	})
})

describe('groupFeedbackByPage', () => {
	it('groups by host and page, newest group and item first', () => {
		const groups = groupFeedbackByPage([
			item('a', '/settings', 1),
			item('b', '/pricing', 5),
			item('c', '/settings', 3),
			item('d', '/settings', 2, 'stg.acme.test'),
		])

		expect(groups.map(group => `${group.host}${group.page}`)).toEqual([
			'app.acme.test/pricing',
			'app.acme.test/settings',
			'stg.acme.test/settings',
		])
		expect(groups[1]?.items.map(entry => entry.id)).toEqual(['c', 'a'])
	})

	it('gives no groups for no feedback', () => {
		expect(groupFeedbackByPage([])).toEqual([])
	})
})
