// @vitest-environment jsdom
import { describe, expect, it } from 'vitest'
import { createLocationPageAdapter } from './location-page.adapter'

const at = (href: string) => {
	const url = new URL(href)
	return createLocationPageAdapter({ host: url.host, pathname: url.pathname, hash: url.hash } as Location)
}

describe('createLocationPageAdapter', () => {
	it('qualifies the path with the host so subdomains stay separate', () => {
		expect(at('https://stg.welligence.com/login').current()).toBe('stg.welligence.com/login')
		expect(at('https://app.welligence.com/login').current()).toBe('app.welligence.com/login')
	})

	it('keeps the port, since a dev site on another port is a different site', () => {
		expect(at('http://localhost:3000/login').current()).toBe('localhost:3000/login')
	})

	it('lowercases the host so casing cannot fork a page', () => {
		expect(at('https://STG.Welligence.com/Login').current()).toBe('stg.welligence.com/Login')
	})

	it('includes hash routes so PocketBase admin screens are separate pages', () => {
		expect(at('http://127.0.0.1:8090/_/#/collections').current()).toBe('127.0.0.1:8090/_/#/collections')
		expect(at('http://127.0.0.1:8090/_/#/logs').current()).toBe('127.0.0.1:8090/_/#/logs')
	})

	it('includes hashbang routes', () => {
		expect(at('https://example.com/#!/settings').current()).toBe('example.com/#!/settings')
	})

	it('keeps ordinary anchor links on the same page', () => {
		expect(at('https://example.com/docs#installation').current()).toBe('example.com/docs')
	})

	it('reads the current hash after navigation without recreating the adapter', () => {
		const location = { host: '127.0.0.1:8090', pathname: '/_/', hash: '#/collections' }
		const adapter = createLocationPageAdapter(location as Location)
		location.hash = '#/logs'
		expect(adapter.current()).toBe('127.0.0.1:8090/_/#/logs')
	})

	it('defaults to the real location when none is given', () => {
		expect(createLocationPageAdapter().current()).toContain(window.location.host)
	})
})
