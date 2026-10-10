import { beforeEach, describe, expect, it, vi } from 'vitest'

type Options = { readonly filter?: string; readonly requestKey?: string }

const getFullList = vi.fn()

vi.mock('./client', () => ({
	getPocketBaseClient: () => ({
		collection: () => ({ getFullList }),
		filter: (expr: string, params: Record<string, unknown>) => `${expr} ${JSON.stringify(params)}`,
	}),
}))

vi.mock('./relations', () => ({
	tagsByTarget: async () => new Map(),
	linksOf: async () => ({ dependsOn: new Map(), relatedTo: new Map() }),
}))

const { createIssuesAdapter } = await import('./issues-adapter')

const record = (id: string, parent = '') => ({
	id,
	kind: 'ticket',
	project: 'p1',
	slug: id,
	title: id,
	status: 'open',
	priority: 'medium',
	parent,
	created: '2026-01-01T00:00:00Z',
	updated: '2026-01-01T00:00:00Z',
})

const serve = (rows: readonly ReturnType<typeof record>[], children: readonly { parent: string }[] = []) =>
	getFullList.mockImplementation(async (options: Options) =>
		options.requestKey?.startsWith('issues.childCounts') ? children : rows,
	)

const calls = (scope: string): Options[] =>
	getFullList.mock.calls.map(([options]) => options as Options).filter(options => options.requestKey?.startsWith(scope))

describe('issues adapter list', () => {
	beforeEach(() => {
		getFullList.mockReset()
	})

	it('adds no parent clause to a plain list', async () => {
		serve([record('a')])

		await createIssuesAdapter().list('acme/web/folio')

		expect(calls('issues.list')[0]?.filter).not.toContain('parent')
		expect(calls('issues.childCounts')).toHaveLength(0)
	})

	it('keeps only parentless issues when asked for roots', async () => {
		serve([record('a')])

		await createIssuesAdapter().list('acme/web/folio', { roots: true })

		expect(calls('issues.list')[0]?.filter).toContain('parent = ""')
	})

	it('filters by parent on the server', async () => {
		serve([record('c', 'a')])

		await createIssuesAdapter().list('acme/web/folio', { parentId: 'a' })

		expect(calls('issues.list')[0]?.filter).toContain('parent = {:p')
		expect(calls('issues.list')[0]?.filter).toContain('"a"')
	})

	it('counts the children of each listed root', async () => {
		serve([record('a'), record('b'), record('c')], [{ parent: 'a' }, { parent: 'a' }, { parent: 'b' }])

		const result = await createIssuesAdapter().list('acme/web/folio', { roots: true })

		expect(result.success && result.value.map(issue => [issue.id, issue.childCount])).toEqual([
			['a', 2],
			['b', 1],
			['c', 0],
		])
	})

	it('counts the children of each listed child', async () => {
		serve([record('c', 'a')], [{ parent: 'c' }])

		const result = await createIssuesAdapter().list('acme/web/folio', { parentId: 'a' })

		expect(result.success && result.value[0]?.childCount).toBe(1)
	})

	it('counts only children, whichever parent or search narrowed the list', async () => {
		serve([record('c', 'a')])

		await createIssuesAdapter().list('acme/web/folio', { parentId: 'a', search: 'x', roots: true })

		const [count] = calls('issues.childCounts')
		expect(count?.filter).toContain('parent != ""')
		expect(count?.filter).not.toContain('parent = ')
		expect(count?.filter).not.toContain('title ~')
	})

	it('counts the children that match the status filter', async () => {
		serve([record('a')])

		await createIssuesAdapter().list('acme/web/folio', { roots: true, status: ['open'] })

		expect(calls('issues.childCounts')[0]?.filter).toContain('status = {:p')
	})

	it('skips the count when nothing was listed', async () => {
		serve([])

		await createIssuesAdapter().list('acme/web/folio', { roots: true })

		expect(calls('issues.childCounts')).toHaveLength(0)
	})

	it('reports a failed count', async () => {
		getFullList.mockImplementation(async (options: Options) => {
			if (options.requestKey?.startsWith('issues.childCounts')) throw new Error('offline')
			return [record('a')]
		})

		const result = await createIssuesAdapter().list('acme/web/folio', { roots: true })

		expect(result).toMatchObject({
			success: false,
			error: { message: expect.stringContaining('Failed to count child issues') },
		})
	})
})
