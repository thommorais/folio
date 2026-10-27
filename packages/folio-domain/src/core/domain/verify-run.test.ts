import { describe, expect, it } from 'vitest'
import { checkCounts, checkFacts, runDuration, runNotice, runOutcome, runTitle, runWhere } from './verify-run'
import type { VerifyCheck, VerifyRun } from './verify-run'

const check = (over: Partial<VerifyCheck> = {}): VerifyCheck => ({
	name: 'test',
	package: '',
	state: 'pass',
	command: '',
	source: '',
	exitCode: undefined,
	durationMs: 0,
	output: '',
	scope: '',
	reason: '',
	...over,
})

const run = (over: Partial<VerifyRun> = {}): VerifyRun => ({
	id: 'r1',
	repo: '',
	path: '',
	goal: '',
	startedAt: new Date('2026-10-26T10:00:00Z'),
	finishedAt: undefined,
	checks: [],
	judgments: [],
	finished: false,
	failed: false,
	lost: false,
	...over,
})

describe('runOutcome', () => {
	it('reads lost before anything else', () => {
		expect(runOutcome(run({ lost: true, failed: true }))).toBe('lost')
	})

	it('reads running until the run finishes', () => {
		expect(runOutcome(run())).toBe('running')
	})

	it('reads failed or passed once finished', () => {
		expect(runOutcome(run({ finished: true, failed: true }))).toBe('failed')
		expect(runOutcome(run({ finished: true }))).toBe('passed')
	})
})

describe('runTitle', () => {
	it('uses the goal', () => {
		expect(runTitle(run({ goal: 'add login' }))).toBe('add login')
	})

	it('falls back when there is no goal', () => {
		expect(runTitle(run())).toBe('Verify run')
	})
})

describe('runWhere', () => {
	it('keeps the owner and name of an ssh remote', () => {
		expect(runWhere(run({ repo: 'git@github.com:thom/folio.git' }))).toBe('thom/folio')
	})

	it('keeps the owner and name of an https remote', () => {
		expect(runWhere(run({ repo: 'https://github.com/thom/folio' }))).toBe('thom/folio')
	})

	it('adds the path inside the repo', () => {
		expect(runWhere(run({ repo: 'git@github.com:thom/folio.git', path: 'apps/web' }))).toBe('thom/folio · apps/web')
	})

	it('keeps a bare name', () => {
		expect(runWhere(run({ repo: 'folio' }))).toBe('folio')
	})
})

describe('runDuration', () => {
	it('shows milliseconds under a second', () => {
		expect(runDuration(420)).toBe('420ms')
	})

	it('shows seconds with one decimal from a second up', () => {
		expect(runDuration(1000)).toBe('1.0s')
		expect(runDuration(12_345)).toBe('12.3s')
	})
})

describe('checkCounts', () => {
	it('counts states in a fixed order and skips the empty ones', () => {
		const got = checkCounts(
			run({
				checks: [
					check({ state: 'not_configured' }),
					check({ state: 'fail' }),
					check({ state: 'pass' }),
					check({ state: 'pass' }),
				],
			}),
		)

		expect(got).toBe('2 pass · 1 fail · 1 not configured')
	})

	it('is empty when the run has no checks', () => {
		expect(checkCounts(run())).toBe('')
	})
})

describe('checkFacts', () => {
	it('lists duration, exit code and scope when present', () => {
		expect(checkFacts(check({ durationMs: 1500, exitCode: 1, scope: 'changed' }))).toEqual([
			'1.5s',
			'exit 1',
			'changed files only',
		])
	})

	it('keeps an exit code of zero', () => {
		expect(checkFacts(check({ exitCode: 0 }))).toEqual(['exit 0'])
	})

	it('is empty for a check that has not run', () => {
		expect(checkFacts(check({ state: 'pending' }))).toEqual([])
	})
})

describe('runNotice', () => {
	it('names the outcome and the run', () => {
		expect(runNotice(run({ goal: 'g', lost: true }))).toBe('Verify run ended early: g')
		expect(runNotice(run({ goal: 'g', finished: true, failed: true }))).toBe('Verify failed: g')
		expect(runNotice(run({ goal: 'g', finished: true }))).toBe('Verify passed: g')
	})
})
