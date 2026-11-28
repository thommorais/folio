import { Link } from '@tanstack/react-router'
import { AnimatePresence, motion, useReducedMotion } from 'motion/react'
import { type FocusEvent, useEffect, useRef, useState } from 'react'
import { useContainer } from '@thom/folio-ui/app/container'
import type { Insight } from './insights'
import { elapsedOn, pauseClock, restartClock, resumeClock, type TickerClock } from './ticker-clock'

const TICK_DURATION = 6000

const linkClass = 'border-dim/30 hover:text-foreground border-b border-dashed transition-colors'

const Line = ({ insight }: { readonly insight: Insight }) => (
	<>
		{insight.before}
		{insight.link &&
			(insight.to === undefined ? (
				insight.link
			) : (
				<Link to={insight.to} params={insight.params} className={linkClass}>
					{insight.link}
				</Link>
			))}
		{insight.after}
	</>
)

const usePaused = (reduced: boolean) => {
	const { pageVisibility } = useContainer()
	const [hovered, setHovered] = useState(false)
	const [focused, setFocused] = useState(false)
	const [hidden, setHidden] = useState(() => !pageVisibility.visible())

	useEffect(() => pageVisibility.onChange(() => setHidden(!pageVisibility.visible())), [pageVisibility])

	const handlers = {
		onMouseEnter: () => setHovered(true),
		onMouseLeave: () => setHovered(false),
		onFocus: () => setFocused(true),
		onBlur: (event: FocusEvent<HTMLDivElement>) => {
			if (!event.currentTarget.contains(event.relatedTarget)) setFocused(false)
		},
	}

	return { paused: reduced || hovered || focused || hidden, handlers }
}

const SummaryTicker = ({ insights }: { readonly insights: readonly Insight[] }) => {
	const reduced = useReducedMotion() === true
	const { paused, handlers } = usePaused(reduced)
	const [index, setIndex] = useState(0)
	const [direction, setDirection] = useState(1)
	const [fast, setFast] = useState(false)
	const [progress, setProgress] = useState(0)
	const clock = useRef<TickerClock>(restartClock(paused, Date.now()))

	useEffect(() => {
		clock.current = paused ? pauseClock(clock.current, Date.now()) : resumeClock(clock.current, Date.now())
	}, [paused])

	const goTo = (next: number) => {
		if (next === index) return

		setFast(true)
		setDirection(next > index ? 1 : -1)
		setIndex(next)
		setProgress(0)
		clock.current = restartClock(paused, Date.now())
	}

	useEffect(() => {
		if (insights.length <= 1 || paused) return

		let raf: number

		const tick = () => {
			const pct = Math.min(elapsedOn(clock.current, Date.now()) / TICK_DURATION, 1)
			setProgress(pct)

			if (pct >= 1) {
				setFast(false)
				setDirection(1)
				setIndex(prev => (prev + 1) % insights.length)
				setProgress(0)
				clock.current = restartClock(false, Date.now())
			}

			raf = requestAnimationFrame(tick)
		}

		raf = requestAnimationFrame(tick)

		return () => cancelAnimationFrame(raf)
	}, [insights.length, paused])

	const current = insights[index % insights.length]

	if (current === undefined) return null

	if (insights.length <= 1) {
		return (
			<p className='text-dim mt-3 max-w-lg text-center text-sm leading-relaxed'>
				<Line insight={current} />
			</p>
		)
	}

	const slideY = (fast ? 8 : 14) * direction
	const motionProps = reduced
		? { initial: { opacity: 0 }, animate: { opacity: 1 }, exit: { opacity: 0 }, transition: { duration: 0.12 } }
		: {
				initial: { y: slideY, opacity: 0, filter: 'blur(4px)' },
				animate: { y: 0, opacity: 1, filter: 'blur(0px)' },
				exit: { y: -slideY, opacity: 0, filter: 'blur(4px)' },
				transition: { duration: fast ? 0.12 : 0.32, ease: [0.16, 1, 0.3, 1] as const },
			}

	return (
		<div className='flex w-full max-w-lg flex-col items-center gap-3' {...handlers}>
			<div className='relative h-10 w-full overflow-hidden'>
				<AnimatePresence mode='wait' initial={false} custom={direction}>
					<motion.div key={current.key} className='absolute inset-0 flex items-center justify-center' {...motionProps}>
						<span className='text-dim text-center text-sm leading-relaxed'>
							<Line insight={current} />
						</span>
					</motion.div>
				</AnimatePresence>
			</div>

			<div className='flex items-center'>
				{insights.map((insight, position) => (
					<button
						key={insight.key}
						type='button'
						aria-label={`Show insight ${position + 1}`}
						aria-current={position === index ? 'true' : undefined}
						className='group/bar relative -my-3 cursor-pointer px-[3px] py-3'
						onClick={() => goTo(position)}
						onMouseEnter={() => goTo(position)}
					>
						<div className='bg-foreground/10 relative h-[2px] w-4 overflow-hidden rounded-full'>
							<div
								className='bg-foreground/40 absolute inset-0 origin-left rounded-full group-hover/bar:scale-x-100!'
								style={{ transform: `scaleX(${position === index ? (reduced ? 1 : progress) : 0})` }}
							/>
						</div>
					</button>
				))}
			</div>
		</div>
	)
}

export { SummaryTicker }
