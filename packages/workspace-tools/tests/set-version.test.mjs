import assert from 'node:assert/strict'
import { cpSync, mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { currentVersion, nextVersion, setVersion, VERSION_FILES } from '../release/set-version.mjs'

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '../../..')

const copyVersionFiles = t => {
	const root = mkdtempSync(join(tmpdir(), 'folio-version-'))
	t.after(() => rmSync(root, { recursive: true }))
	for (const file of VERSION_FILES) cpSync(join(ROOT, file), join(root, file), { recursive: true })
	return root
}

test('raises the version by one step', () => {
	assert.equal(nextVersion('1.2.3', 'patch'), '1.2.4')
	assert.equal(nextVersion('1.2.3', 'minor'), '1.3.0')
	assert.equal(nextVersion('1.2.3', 'major'), '2.0.0')
})

test('accepts an exact version that is not older', () => {
	assert.equal(nextVersion('1.9.0', '1.10.0'), '1.10.0')
	assert.equal(nextVersion('1.0.0', '1.0.0'), '1.0.0')
	assert.throws(() => nextVersion('1.10.0', '1.9.0'), /older than 1\.10\.0/)
})

test('refuses a version that is not X.Y.Z', () => {
	for (const input of ['', 'v1.0.0', '1.0', '1.0.0-beta.1', '01.0.0', '1.0.0; ls'])
		assert.throws(() => nextVersion('1.0.0', input), /patch, minor, major or X\.Y\.Z/)
})

test('every version file of the repository has the same version', () => {
	assert.match(currentVersion(ROOT), /^\d+\.\d+\.\d+$/)
})

test('writes the version in every file and changes nothing else', t => {
	const root = copyVersionFiles(t)
	const before = currentVersion(root)

	assert.equal(setVersion(root, '97.98.99'), '97.98.99')

	assert.equal(currentVersion(root), '97.98.99')
	for (const file of VERSION_FILES) {
		const original = readFileSync(join(ROOT, file), 'utf8').split('\n')
		const changed = readFileSync(join(root, file), 'utf8').split('\n')
		assert.equal(changed.length, original.length, file)
		const lines = changed.filter((line, index) => line !== original[index])
		assert.ok(lines.length > 0, file)
		for (const line of lines) assert.match(line, /version"? ?[:=] ?"97\.98\.99"/, file)
	}
	assert.notEqual(before, '97.98.99')
})

test('moves only the local crates in Cargo.lock', t => {
	const root = copyVersionFiles(t)
	setVersion(root, '97.98.99')

	const blocks = readFileSync(join(root, 'Cargo.lock'), 'utf8').split('[[package]]\n').slice(1)
	for (const block of blocks)
		assert.equal(block.includes('version = "97.98.99"'), !block.includes('\nsource = '), block.split('\n')[0])
})
