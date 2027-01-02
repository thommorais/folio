import { readFileSync, realpathSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const JSON_VERSION = /(?<=^\s*"version": ")[^"]+/m
const WORKSPACE_VERSION = /(?<=^\[workspace\.package\]\nversion = ")[^"]+/m
const LOCAL_CRATE_VERSIONS = /(?<=^\[\[package\]\]\nname = "[^"]+"\nversion = ")[^"]+(?="\n(?!source = ))/gm

const PATTERNS = {
	'Cargo.toml': WORKSPACE_VERSION,
	'Cargo.lock': LOCAL_CRATE_VERSIONS,
	'apps/cli/package.json': JSON_VERSION,
	'apps/verify/package.json': JSON_VERSION,
	'apps/verify/plugin/.claude-plugin/plugin.json': JSON_VERSION,
	'apps/review/package.json': JSON_VERSION,
	'apps/review/plugin/.claude-plugin/plugin.json': JSON_VERSION,
	'apps/desktop/package.json': JSON_VERSION,
	'apps/desktop/src-tauri/package.json': JSON_VERSION,
	'apps/desktop/src-tauri/tauri.conf.json': JSON_VERSION,
}

const VERSION_FILES = Object.keys(PATTERNS)

const EXACT = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/

const parse = version => EXACT.exec(version)?.slice(1).map(Number)

const isOlder = (left, right) => {
	const index = left.findIndex((part, position) => part !== right[position])
	return index !== -1 && left[index] < right[index]
}

const nextVersion = (current, bump) => {
	const [major, minor, patch] = parse(current)
	if (bump === 'major') return `${major + 1}.0.0`
	if (bump === 'minor') return `${major}.${minor + 1}.0`
	if (bump === 'patch') return `${major}.${minor}.${patch + 1}`
	const exact = parse(bump)
	if (!exact) throw new Error(`"${bump}" is not a version. Use patch, minor, major or X.Y.Z.`)
	if (isOlder(exact, [major, minor, patch])) throw new Error(`${bump} is older than ${current}.`)
	return bump
}

const currentVersion = root => {
	const found = VERSION_FILES.map(file => {
		const versions = new Set(readFileSync(join(root, file), 'utf8').match(PATTERNS[file]))
		if (versions.size !== 1) throw new Error(`${file} has ${versions.size} versions. Expected 1.`)
		return { file, version: [...versions][0] }
	})
	const { version } = found[0]
	const different = found.filter(item => item.version !== version)
	if (different.length > 0)
		throw new Error(`Expected ${version}: ${different.map(item => `${item.file} has ${item.version}`).join(', ')}`)
	return version
}

const setVersion = (root, bump) => {
	const version = nextVersion(currentVersion(root), bump)
	for (const file of VERSION_FILES) {
		const path = join(root, file)
		writeFileSync(path, readFileSync(path, 'utf8').replace(PATTERNS[file], version))
	}
	return version
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
	try {
		process.stdout.write(`${setVersion(process.cwd(), process.argv[2] ?? '')}\n`)
	} catch (error) {
		process.stderr.write(`set-version: ${error.message}\n`)
		process.exitCode = 1
	}
}

export { currentVersion, nextVersion, setVersion, VERSION_FILES }
