import { mkdir, readFile, writeFile } from 'node:fs/promises'
import glob from 'fast-glob'

const sum = (into, from) => {
	for (const [key, count] of Object.entries(from))
		into[key] = Array.isArray(count)
			? count.map((hits, index) => hits + (into[key]?.[index] ?? 0))
			: count + (into[key] ?? 0)
}

const merge = (into, file) => {
	const existing = into[file.path]
	if (!existing) {
		into[file.path] = file
		return
	}
	sum(existing.s, file.s)
	sum(existing.f, file.f)
	sum(existing.b, file.b)
}

const reports = await glob(['apps/*/coverage/coverage-final.json', 'packages/**/coverage/coverage-final.json'], {
	ignore: ['**/node_modules/**'],
})
const merged = {}
for (const report of reports)
	for (const file of Object.values(JSON.parse(await readFile(report, 'utf8')))) merge(merged, file)

await mkdir('coverage', { recursive: true })
await writeFile('coverage/coverage-final.json', JSON.stringify(merged))
console.log(`Merged ${reports.length} coverage reports into coverage/coverage-final.json`)
