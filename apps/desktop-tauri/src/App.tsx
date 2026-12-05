import { useState } from 'react'
import { api } from './api'
import type { Project, Ticket, Workspace } from './types'

const statusLabel: Record<string, string> = {
	open: 'Open',
	in_progress: 'In progress',
	done: 'Done',
	cancelled: 'Cancelled',
}

export default function App() {
	const [path, setPath] = useState('.')
	const [workspace, setWorkspace] = useState<Workspace | null>(null)
	const [projects, setProjects] = useState<Project[]>([])
	const [project, setProject] = useState<string | null>(null)
	const [tickets, setTickets] = useState<Ticket[]>([])
	const [ticket, setTicket] = useState<Ticket | null>(null)
	const [error, setError] = useState<string | null>(null)
	const [busy, setBusy] = useState(false)

	async function open() {
		setBusy(true)
		setError(null)
		try {
			const next = await api.openWorkspace(path)
			const list = await api.listProjects()
			setWorkspace(next)
			setProjects(list)
			setProject(null)
			setTickets([])
			setTicket(null)
		} catch (reason) {
			setError(String(reason))
		} finally {
			setBusy(false)
		}
	}

	async function chooseProject(slug: string) {
		setProject(slug)
		setTicket(null)
		setError(null)
		try {
			setTickets(await api.listTickets(slug))
		} catch (reason) {
			setError(String(reason))
		}
	}

	async function chooseTicket(slug: string) {
		if (!project) return
		setError(null)
		try {
			setTicket(await api.showTicket(project, slug))
		} catch (reason) {
			setError(String(reason))
		}
	}

	if (!workspace) {
		return (
			<main className="welcome">
				<div className="welcome-card">
					<p className="eyebrow">local-first project memory</p>
					<h1>folio</h1>
					<p className="muted">
						Open a folder that contains a <code>folio.toml</code> workspace.
					</p>
					<form
						onSubmit={event => {
							event.preventDefault()
							void open()
						}}
					>
						<input
							value={path}
							onChange={event => setPath(event.target.value)}
							placeholder="/path/to/workspace"
							spellCheck={false}
							autoFocus
						/>
						<button type="submit" disabled={busy}>
							{busy ? 'Opening…' : 'Open workspace'}
						</button>
					</form>
					{error ? <p className="error">{error}</p> : null}
				</div>
			</main>
		)
	}

	return (
		<div className="shell">
			<aside className="sidebar">
				<div className="brand">
					<span className="brand-mark">f</span>
					<span>folio</span>
				</div>
				<div className="workspace-name">{workspace.name}</div>
				<nav>
					{projects.map(item => (
						<button
							key={item.slug}
							className={item.slug === project ? 'project active' : 'project'}
							onClick={() => void chooseProject(item.slug)}
						>
							<span>{item.name}</span>
							<small>{item.domain || item.slug}</small>
						</button>
					))}
				</nav>
				<footer>
					<span>{workspace.projects} projects</span>
					<span>{workspace.tickets} tickets</span>
				</footer>
			</aside>

			<section className="list">
				<header>
					<h2>{projects.find(item => item.slug === project)?.name ?? 'Tickets'}</h2>
					<span>{tickets.length}</span>
				</header>
				<div className="rows">
					{tickets.map(item => (
						<button
							key={item.slug}
							className={ticket?.slug === item.slug ? 'row active' : 'row'}
							onClick={() => void chooseTicket(item.slug)}
						>
							<span className={`dot ${item.status}`} />
							<div>
								<strong>{item.title}</strong>
								<small>
									{statusLabel[item.status] ?? item.status} · {item.priority}
									{item.note ? ` · ${item.note}` : ''}
								</small>
							</div>
						</button>
					))}
					{project && tickets.length === 0 ? (
						<p className="empty">No tickets in this project.</p>
					) : null}
				</div>
			</section>

			<main className="detail">
				{error ? <p className="error">{error}</p> : null}
				{ticket ? (
					<article>
						<p className="eyebrow">{ticket.slug}</p>
						<h1>{ticket.title}</h1>
						<div className="meta">
							<span className={`pill ${ticket.status}`}>
								{statusLabel[ticket.status] ?? ticket.status}
							</span>
							<span>{ticket.priority}</span>
							{ticket.size ? <span>size {ticket.size}</span> : null}
							{ticket.tags.map(tag => (
								<span className="tag" key={tag}>
									{tag}
								</span>
							))}
						</div>
						{ticket.note ? <p className="note">{ticket.note}</p> : null}
						<div className="body">
							{ticket.body || <span className="muted">No body yet.</span>}
						</div>
						{ticket.resolution ? (
							<section className="resolution">
								<h3>Resolution</h3>
								<p>{ticket.resolution}</p>
							</section>
						) : null}
					</article>
				) : (
					<div className="placeholder">
						<p className="eyebrow">folio desktop</p>
						<h1>Select a ticket</h1>
						<p className="muted">
							Choose a project, then a ticket. The window is a read-only scaffold right
							now.
						</p>
					</div>
				)}
			</main>
		</div>
	)
}
