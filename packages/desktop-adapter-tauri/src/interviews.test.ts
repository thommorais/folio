import { describe, expect, it, vi } from 'vitest'
import type { InterviewDto } from './dto'
import { createTauriInterviews } from './interviews'
import type { Invoke } from './invoke'

const interviewDto: InterviewDto = {
	id: 'i1',
	project_id: 'p1',
	slug: 'storage',
	topic: 'Storage',
	status: 'completed',
	ticket_id: 't1',
	terms: [],
	questions: [
		{
			id: 'q1',
			round: 1,
			deps: [],
			title: 'Which format?',
			body: '',
			options: [],
			recommendation: null,
			status: 'answered',
			durable: true,
			answer: { kind: 'text', option: null, text: 'Markdown' },
			thread: [],
		},
	],
	created_by: 'sam',
	finished_at: '2026-12-22T12:00:00Z',
	created_at: '2026-12-22T11:00:00Z',
	updated_at: '2026-12-22T12:00:00Z',
}

describe('createTauriInterviews', () => {
	it('finishes an interview with its answer and document', async () => {
		const invoke = vi.fn(async () => ({
			interview: interviewDto,
			ticket: 'choose-storage',
			resolved: true,
			decisions: 1,
		}))

		const result = await createTauriInterviews(invoke as unknown as Invoke).finish('folio', 'storage', {
			answer: 'Markdown',
			doc: '# Design',
		})

		expect(invoke).toHaveBeenCalledWith('finish_interview', {
			project: 'folio',
			interview: 'storage',
			answer: 'Markdown',
			doc: '# Design',
		})
		expect(result).toMatchObject({
			success: true,
			data: {
				decisions: 1,
				ticket: 'choose-storage',
				resolved: true,
				interview: { slug: 'storage', status: 'completed', questions: [{ durable: true }] },
			},
		})
	})

	it('reports an open question as a conflict', async () => {
		const invoke = vi.fn(() => Promise.reject('conflict: question q1 is still open; answer or skip it first'))

		const result = await createTauriInterviews(invoke as unknown as Invoke).finish('folio', 'storage', {
			answer: 'Markdown',
			doc: '# Design',
		})

		expect(result).toEqual({ success: false, error: 'conflict' })
	})
})
