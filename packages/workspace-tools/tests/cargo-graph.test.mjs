import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { dirname, join, relative } from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '../../..')

const readJson = path => JSON.parse(readFileSync(path, 'utf8'))

const { packages } = JSON.parse(
	execFileSync('cargo', ['metadata', '--no-deps', '--offline', '--format-version', '1'], {
		cwd: root,
		encoding: 'utf8',
		maxBuffer: 64 * 1024 * 1024,
	}),
)

const crates = packages.map(crate => {
	const dir = dirname(crate.manifest_path)
	return { dir, crate, manifest: readJson(join(dir, 'package.json')) }
})

const nameByDir = new Map(crates.map(({ dir, manifest }) => [dir, manifest.name]))
const crateNames = new Set(nameByDir.values())

for (const { dir, crate, manifest } of crates) {
	test(`${relative(root, dir)}/package.json declares the crates that Cargo.toml uses`, () => {
		const used = crate.dependencies.filter(dep => dep.path).map(dep => nameByDir.get(dep.path))
		const declared = Object.keys({ ...manifest.dependencies, ...manifest.devDependencies }).filter(name =>
			crateNames.has(name),
		)

		assert.deepEqual(declared.sort(), [...new Set(used)].sort())
	})
}

test('a change in the root Cargo files runs the checks of every crate', () => {
	const { namedInputs } = readJson(join(root, 'nx.json'))

	for (const file of ['Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml']) {
		assert.ok(namedInputs.sharedGlobals.includes(`{workspaceRoot}/${file}`), file)
	}
})
