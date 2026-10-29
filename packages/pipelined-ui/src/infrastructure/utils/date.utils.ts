export const formatDate = (timestamp: number): string => new Date(timestamp).toLocaleString()

const MINUTE = 60_000
const HOUR = 3_600_000
const DAY = 86_400_000

export const formatRelative = (timestamp: number, now: number = Date.now()): string => {
	const elapsed = now - timestamp

	if (elapsed < MINUTE) return 'just now'
	if (elapsed < HOUR) {
		const minutes = Math.floor(elapsed / MINUTE)
		return `${minutes}m ago`
	}
	if (elapsed < DAY) {
		const hours = Math.floor(elapsed / HOUR)
		return `${hours}h ago`
	}

	const days = Math.floor(elapsed / DAY)
	if (days < 7) return `${days}d ago`

	return new Date(timestamp).toLocaleDateString()
}
