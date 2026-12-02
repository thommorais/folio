import { Toast } from '@journ/bloom/toast'
import { createContext, useContext, useEffect, useState } from 'react'
import { isUnread, markRead, unreadCount, type NeedsYouItem, type ReadMarks } from '@thom/folio-domain/core/domain/needs-you'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useContainer } from './container'
import { useNeedsYou, type NeedsYouState } from './use-needs-you'

type NeedsYouFeed = {
	readonly state: NeedsYouState
	readonly isUnread: (item: NeedsYouItem) => boolean
	readonly open: (item: NeedsYouItem) => void
}

const FeedContext = createContext<NeedsYouFeed | undefined>(undefined)

const NO_MARKS: ReadMarks = {}

const useReadMarks = () => {
	const { readMarks } = useContainer()
	const [marks, setMarks] = useState<ReadMarks | undefined>(readMarks ? undefined : NO_MARKS)

	useEffect(() => {
		if (!readMarks) return

		let current = true
		void readMarks.load().then(result => {
			if (!current) return
			if (!result.success) Toast.show.error(`Failed to load the read items: ${result.error.message}`)
			setMarks(result.success ? result.value : NO_MARKS)
		})

		return () => {
			current = false
		}
	}, [readMarks])

	const save = (next: ReadMarks) => {
		setMarks(next)
		void readMarks?.save(next).then(result => {
			if (!result.success) Toast.show.error(`Failed to save the read items: ${result.error.message}`)
		})
	}

	return { marks, save }
}

const NeedsYouProvider = ({ children }: { readonly children: React.ReactNode }) => {
	const { badge } = useContainer()
	const feed = useNeedsYou()
	const { marks, save } = useReadMarks()

	const items = feed.status === Status.Ready ? feed.items : undefined
	const count = items && marks ? unreadCount(items, marks) : undefined

	useEffect(() => {
		if (!badge || count === undefined) return

		void badge.show(count).then(result => {
			if (!result.success) Toast.show.error(`Failed to update the Dock badge: ${result.error.message}`)
		})
	}, [badge, count])

	const value: NeedsYouFeed = {
		state: feed.status === Status.Ready && !marks ? { status: Status.Loading } : feed,
		isUnread: item => (marks ? isUnread(item, marks) : false),
		open: item => {
			if (items && marks) save(markRead(marks, item, items))
		},
	}

	return <FeedContext.Provider value={value}>{children}</FeedContext.Provider>
}

const useNeedsYouFeed = (): NeedsYouFeed | undefined => useContext(FeedContext)

export { NeedsYouProvider, useNeedsYouFeed }
export type { NeedsYouFeed }
