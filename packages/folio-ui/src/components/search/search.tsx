import { useNavigate } from '@tanstack/react-router'
import {
	BookText,
	Folder,
	FolderKanban,
	Layers,
	Lightbulb,
	NotebookPen,
	Search as SearchIcon,
	Ticket,
} from 'lucide-react'
import { motion, useReducedMotion } from 'motion/react'
import { type ReactNode, useEffect, useMemo, useRef, useState } from 'react'
import { useHotkeys } from 'react-hotkeys-hook'
import { CommandPalette } from '@journ/bloom/command-palette'
import { SEARCH_KIND, SEARCH_KINDS, type SearchHit, type SearchKind } from '@thom/folio-domain/core/ports/search'
import { matchPlaces, PLACE_KIND, type Place } from '@thom/folio-domain/core/domain/places'
import { useClients } from '@thom/folio-ui/app/use-clients'
import { useDomains } from '@thom/folio-ui/app/use-domains'
import { useProjects } from '@thom/folio-ui/app/use-projects'
import { useSearch } from '@thom/folio-ui/app/use-search'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useSearchStore } from '@thom/folio-ui/app/search-store'
import { pastedPath } from './pasted-path'
import { webOrigin } from '@thom/folio-ui/routing/web-origin'

type Shortcut = {
	readonly id: string
	readonly title: string
	readonly action: () => void
}

const kindIcons: Record<SearchKind, typeof BookText> = {
	knowledge: Lightbulb,
	ticket: Ticket,
	plan: FolderKanban,
	doc: NotebookPen,
	journal: BookText,
}

// A key that misses leaves the group with no heading at all, so this covers
// every kind the palette asks for.
const groupLabels: Record<SearchKind | 'shortcut' | 'domain' | 'project', string> = {
	shortcut: 'Shortcuts',
	domain: 'Domains',
	project: 'Projects',
	knowledge: 'Knowledge',
	ticket: 'Tickets',
	plan: 'Plans',
	doc: 'Docs',
	journal: 'Journal',
}

const PlaceRow = ({ place }: { place: Place }) => {
	const Icon = place.kind === PLACE_KIND.DOMAIN ? Layers : Folder

	return (
		<div className='flex w-full items-center gap-3'>
			<Icon className='text-dim size-4 shrink-0' />
			<span className='max-w-[45%] shrink-0 truncate'>{place.title}</span>
			<span className='text-dimmer ml-auto shrink-0 pl-2 text-xs'>{place.context}</span>
		</div>
	)
}

const HitRow = ({ hit, index }: { hit: SearchHit; index: number }) => {
	const Icon = kindIcons[hit.kind]
	const reduced = useReducedMotion()

	const content = (
		<div className='flex w-full items-center gap-3'>
			<Icon className='text-dim size-4 shrink-0' />
			{/* The title identifies the hit, so it keeps its share of the row
			    rather than being squeezed out by a long snippet. */}
			<span className='max-w-[45%] shrink-0 truncate'>{hit.title}</span>
			{hit.snippet && <span className='text-dim hidden min-w-0 flex-1 truncate text-xs md:block'>{hit.snippet}</span>}
			<span className='text-dimmer ml-auto shrink-0 pl-2 text-xs'>{hit.projectSlug}</span>
		</div>
	)

	if (reduced) return content

	return (
		<motion.div
			className='w-full'
			initial={{ opacity: 0, y: 4 }}
			animate={{ opacity: 1, y: 0 }}
			transition={{ duration: 0.18, ease: [0.16, 1, 0.3, 1], delay: Math.min(index, 6) * 0.02 }}
		>
			{content}
		</motion.div>
	)
}

const Search = () => {
	const navigate = useNavigate()
	const setOpen = useSearchStore(state => state.setOpen)
	const [term, setTerm] = useState('')
	const [debounced, setDebounced] = useState('')
	const wrapper = useRef<HTMLDivElement>(null)
	const list = useRef<HTMLDivElement>(null)

	// Multi-word queries are usually mid-typing, and each costs a request per project.
	const delay = term.trim().split(/\s+/u).length > 1 ? 700 : 200

	useEffect(() => {
		const timer = setTimeout(() => setDebounced(term), delay)
		return () => clearTimeout(timer)
	}, [term, delay])

	const { hits, isFetching } = useSearch(debounced)

	const clientsState = useClients()
	const domainsState = useDomains()
	const projectsState = useProjects()

	const places = useMemo(() => {
		if (
			clientsState.status !== Status.Ready ||
			domainsState.status !== Status.Ready ||
			projectsState.status !== Status.Ready
		) {
			return []
		}

		return matchPlaces(term, {
			clients: clientsState.clients,
			domains: domainsState.domains,
			projects: projectsState.projects,
		})
	}, [term, clientsState, domainsState, projectsState])

	const placeGroups = [PLACE_KIND.DOMAIN, PLACE_KIND.PROJECT]
		.map(kind => ({ kind, places: places.filter(place => place.kind === kind) }))
		.filter(group => group.places.length > 0)

	useHotkeys('esc', () => setOpen(false), { enableOnFormTags: true })

	const shortcuts: readonly Shortcut[] = useMemo(
		() => [
			{
				id: 'sc-view-projects',
				title: 'View clients',
				action: () => {
					setOpen(false)
					void navigate({ to: '/' })
				},
			},
		],
		[navigate, setOpen],
	)

	const openPlace = (place: Place) => {
		setOpen(false)

		if (place.slug === undefined) {
			void navigate({ to: '/$client/$domain', params: { client: place.client, domain: place.domain } })
			return
		}

		void navigate({
			to: '/$client/$domain/$slug',
			params: { client: place.client, domain: place.domain, slug: place.slug },
		})
	}

	const openHit = (hit: SearchHit) => {
		setOpen(false)

		// Knowledge belongs to no project, so it has none of the path the
		// other kinds route by and lives at the top level instead.
		if (hit.kind === SEARCH_KIND.KNOWLEDGE) {
			void navigate({ to: '/knowledge/$note', params: { note: hit.slug } })
			return
		}

		const scope = { client: hit.clientSlug, domain: hit.domainSlug, slug: hit.projectSlug }

		if (hit.kind === SEARCH_KIND.PLAN) {
			void navigate({ to: '/$client/$domain/$slug/plans/$plan', params: { ...scope, plan: hit.id } })
			return
		}

		if (hit.kind === SEARCH_KIND.TICKET) {
			void navigate({ to: '/$client/$domain/$slug/tickets/$ticket', params: { ...scope, ticket: hit.slug } })
			return
		}

		// Docs and journal entries share one route: both are entries addressed
		// by slug.
		void navigate({ to: '/$client/$domain/$slug/journal/$entry', params: { ...scope, entry: hit.slug } })
	}

	const grouped = useMemo(() => {
		const groups = new Map<SearchKind, SearchHit[]>()

		for (const hit of hits) {
			const group = groups.get(hit.kind) ?? []
			group.push(hit)
			groups.set(hit.kind, group)
		}

		// SEARCH_KINDS is the display order, so a kind added there shows up here
		// without a second list to keep in step.
		return SEARCH_KINDS.flatMap(kind => {
			const group = groups.get(kind)
			return group && group.length > 0 ? [[kind, group] as const] : []
		})
	}, [hits])

	const matchingShortcuts = debounced
		? shortcuts.filter(shortcut => shortcut.title.toLowerCase().includes(debounced.toLowerCase()))
		: shortcuts

	// Feeds the list's natural height to CSS so the modal animates instead of jumping.
	useEffect(() => {
		if (!list.current || !wrapper.current) return

		const el = list.current
		const target = wrapper.current
		let frame: number

		const observer = new ResizeObserver(() => {
			frame = requestAnimationFrame(() => {
				target.style.setProperty('--search-list-height', `${el.offsetHeight}px`)
			})
		})

		observer.observe(el)

		return () => {
			cancelAnimationFrame(frame)
			observer.unobserve(el)
		}
	}, [])

	let body: ReactNode = null
	if (hits.length === 0 && places.length === 0 && debounced && !isFetching) {
		body = <CommandPalette.Empty>No results found for "{debounced}".</CommandPalette.Empty>
	}

	return (
		<CommandPalette.Frame
			shouldFilter={false}
			className='search-container bg-background border-border relative h-[495px] w-full gap-0 overflow-hidden border p-0 backdrop-blur-lg dark:bg-[#0C0C0C]/99'
		>
			<div
				className='border-border relative border-b [&_[data-slot=combobox-input]]:border-0 [&_[data-slot=combobox-input]]:outline-none'
				onPaste={event => {
					const path = pastedPath(event.clipboardData.getData('text'), webOrigin())
					if (path === undefined) return

					event.preventDefault()
					setOpen(false)
					void navigate({ href: path })
				}}
			>
				<CommandPalette.Input
					autoFocus
					placeholder='Type a command or search...'
					value={term}
					onValueChange={setTerm}
					className='h-[55px] px-4 py-0 focus-visible:shadow-none'
				/>

				{isFetching && (
					<div className='absolute bottom-0 h-[2px] w-full overflow-hidden'>
						<div className='animate-slide-effect absolute top-[1px] h-full w-40 bg-gradient-to-r from-gray-200 via-black via-80% to-gray-200 dark:from-gray-800 dark:via-white dark:via-80% dark:to-gray-800' />
					</div>
				)}
			</div>

			<div className='global-search-list px-2' ref={wrapper}>
				<CommandPalette.List ref={list} className='scrollbar-hide max-h-[350px] overflow-x-hidden'>
					{body}

					{matchingShortcuts.length > 0 && (
						<CommandPalette.Group heading={groupLabels.shortcut}>
							{matchingShortcuts.map(shortcut => (
								<CommandPalette.Item
									key={shortcut.id}
									value={shortcut.id}
									onSelect={shortcut.action}
									className='group/item flex flex-col items-start gap-1 py-2 text-sm'
								>
									<div className='flex w-full items-center gap-2'>
										<SearchIcon className='text-dim size-4 shrink-0' />
										{shortcut.title}
									</div>
								</CommandPalette.Item>
							))}
						</CommandPalette.Group>
					)}

					{placeGroups.map(group => (
						<CommandPalette.Group key={group.kind} heading={groupLabels[group.kind]}>
							{group.places.map(place => (
								<CommandPalette.Item
									key={`${place.kind}-${place.id}`}
									value={`${place.kind}-${place.id}`}
									onSelect={() => {
										openPlace(place)
									}}
									className='group/item flex cursor-pointer flex-col items-start gap-1 py-2 text-sm'
								>
									<PlaceRow place={place} />
								</CommandPalette.Item>
							))}
						</CommandPalette.Group>
					))}

					{grouped.map(([kind, items]) => (
						<CommandPalette.Group key={kind} heading={groupLabels[kind]}>
							{items.map((hit, index) => (
								<CommandPalette.Item
									key={`${hit.kind}-${hit.id}`}
									value={`${hit.kind}-${hit.id}`}
									onSelect={() => {
										openHit(hit)
									}}
									className='group/item flex cursor-pointer flex-col items-start gap-1 py-2 text-sm'
								>
									<HitRow hit={hit} index={index} />
								</CommandPalette.Item>
							))}
						</CommandPalette.Group>
					))}
				</CommandPalette.List>
			</div>
		</CommandPalette.Frame>
	)
}

export { Search }
