const FEEDBACK_KINDS = ['thread', 'doc'] as const
const FEEDBACK_STATUSES = ['open', 'resolved', 'dismissed'] as const

type FeedbackKind = (typeof FEEDBACK_KINDS)[number]
type FeedbackStatus = (typeof FEEDBACK_STATUSES)[number]

type FeedbackMessage = {
	readonly id: string
	readonly author: string
	readonly content: string
	readonly createdAt: Date
}

type FeedbackCorrection = {
	readonly id: string
	readonly author: string
	readonly content: string
	readonly resolved: boolean
	readonly createdAt: Date
}

type Feedback = {
	readonly id: string
	readonly projectId: string
	readonly ticketId?: string
	readonly kind: FeedbackKind
	readonly page: string
	readonly host: string
	readonly author: string
	readonly content: string
	readonly status: FeedbackStatus
	readonly messages: readonly FeedbackMessage[]
	readonly corrections: readonly FeedbackCorrection[]
	readonly createdAt: Date
	readonly updatedAt: Date
}

type FeedbackPage = {
	readonly page: string
	readonly host: string
	readonly items: readonly Feedback[]
}

const groupFeedbackByPage = (items: readonly Feedback[]): readonly FeedbackPage[] => {
	const pages = new Map<string, FeedbackPage>()
	for (const item of items) {
		const key = `${item.host}\u0000${item.page}`
		const existing = pages.get(key)
		pages.set(
			key,
			existing
				? { ...existing, items: [...existing.items, item] }
				: { page: item.page, host: item.host, items: [item] },
		)
	}
	return [...pages.values()]
}

export { FEEDBACK_KINDS, FEEDBACK_STATUSES, groupFeedbackByPage }
export type { Feedback, FeedbackCorrection, FeedbackKind, FeedbackMessage, FeedbackPage, FeedbackStatus }
