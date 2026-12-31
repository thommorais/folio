use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, bail};
use chrono::{DateTime, Utc};
use flate2::Compression;
use flate2::write::GzEncoder;
use folio_adapter_claude::ClaudeSource;
use folio_adapter_codex::CodexSource;
use folio_adapter_markdown::MarkdownStore;
use folio_application::capture::{CaptureSource, SessionRef};
use folio_application::capture_service::{
    CaptureService, Import, ImportRequest, RawArchive, TicketResolver, TurnEnds, WorkTree,
    WorkTreeState,
};
use folio_application::ports::{ProjectStore, SessionStore};
use folio_domain::{
    CapturePolicy, DomainError, DomainResult, Id, Project, Session, SessionStatus, Slug,
    session_storage_key,
};

use crate::cli::{Agent, CaptureCommand};
use crate::commands::{
    POST_TOOL, Resolution, git_output, guess_ticket, hook_project, hooks_off, live_projects,
    live_tickets, resolve_project, resolve_ticket, workspace_root,
};
use crate::consent::{Channel, Notices};
use crate::failure::Failure;
use crate::gitignore::GitIgnore;
use crate::integrations;
use crate::observation::{self, Attempt, Observation};
use crate::output;
use crate::runtime::{self, SystemClock, UlidSource};
use crate::scope;

const RAW: &str = ".folio/capture/raw";
const FRESH_SECONDS: i64 = 60;
const OTHER_SESSION: &str = "session_id is not the session of the transcript";

pub fn run(root: Option<PathBuf>, command: CaptureCommand) -> anyhow::Result<()> {
    match command {
        CaptureCommand::Import {
            path,
            source,
            project,
            since,
            dry_run,
            with_thinking,
            force: _,
        } => {
            let target = Target::find(root, capture_source(source), path, project)?;
            import(target, since, dry_run, with_thinking)
        }
        CaptureCommand::Watch {
            path,
            source,
            project,
            interval,
            once,
            with_thinking,
        } => {
            let target = Target::find(root, capture_source(source), path, project)?;
            watch(target, interval, once, with_thinking)
        }
        CaptureCommand::Hook {
            observed: Some(event),
            ..
        } => observe(root, &event),
        CaptureCommand::Hook { event, .. } => {
            crate::commands::run_hook(root, event.as_deref().unwrap_or_default())
        }
        CaptureCommand::Prune {
            before_days,
            dry_run,
        } => prune(root, before_days, dry_run),
        CaptureCommand::Status => status(root),
    }
}

struct Target {
    root: PathBuf,
    store: MarkdownStore,
    project: Project,
    source: &'static dyn CaptureSource,
    origin: PathBuf,
    references: Vec<SessionRef>,
}

impl Target {
    fn find(
        root: Option<PathBuf>,
        source: &'static dyn CaptureSource,
        path: Option<PathBuf>,
        project: Option<String>,
    ) -> anyhow::Result<Self> {
        let origin = match path {
            Some(path) => path,
            None => source
                .default_roots()?
                .into_iter()
                .next()
                .context("no capture root")?,
        };
        let root = workspace_root(root)?;
        let store = MarkdownStore::new(root.clone());
        let projects = live_projects(&store)?;
        if projects.is_empty() {
            bail!("no projects; create one with folio project create");
        }
        let project = match scope::optional(&root, project)? {
            Some(reference) => {
                let slug = Slug::parse(&reference)?;
                ProjectStore::by_slug(&store, &slug)?
                    .filter(|project| !project.audit.is_deleted())
                    .ok_or_else(|| Failure::not_found(format!("project {reference} not found")))?
            }
            None if projects.len() == 1 => projects[0].clone(),
            None => bail!(Failure::rejected(
                "workspace has several projects; pass --project"
            )),
        };
        let references = source.discover(std::slice::from_ref(&origin))?;
        if references.is_empty() {
            bail!(Failure::not_found(format!(
                "no {} transcripts found",
                source.name()
            )));
        }
        Ok(Self {
            root,
            store,
            project,
            source,
            origin,
            references,
        })
    }

    fn request<'a>(
        &'a self,
        references: &'a [SessionRef],
        with_thinking: bool,
        dry_run: bool,
        live: bool,
    ) -> ImportRequest<'a> {
        ImportRequest {
            project: &self.project.id,
            source: self.source,
            origin: &self.origin,
            references,
            with_thinking,
            dry_run,
            live,
        }
    }

    fn captured(&self, reference: &SessionRef) -> DomainResult<Option<Session>> {
        self.store.by_source(
            &self.project.id,
            self.source.name(),
            &reference.source_session_id,
        )
    }
}

fn with_service<T>(
    root: &Path,
    store: &MarkdownStore,
    channel: Channel,
    act: impl FnOnce(&CaptureService<MarkdownStore>) -> T,
) -> T {
    act(&CaptureService {
        store,
        consent: &Notices { root, channel },
        raw: &GzipArchive { root },
        work_tree: &GitWorkTree,
        ignored: &GitIgnore::default(),
        tickets: &Tickets { store },
        clock: &SystemClock,
        ids: &UlidSource,
    })
}

fn import(
    target: Target,
    since: Option<u32>,
    dry_run: bool,
    with_thinking: bool,
) -> anyhow::Result<()> {
    if switched_off() {
        return Ok(());
    }
    let _lock = runtime::lock(target.root.clone())?;
    let references = changed_within(target.references.clone(), since)?;
    let imported = with_service(&target.root, &target.store, Channel::Terminal, |service| {
        service.import(&target.request(&references, with_thinking, dry_run, false))
    })?;
    let slug = &target.project.slug;
    match imported {
        Import::Off => println!("capture is off for {slug}"),
        Import::Done { sessions, events } => {
            let verb = if dry_run { "would import" } else { "imported" };
            println!("{verb} {sessions} sessions, {events} events into {slug}");
        }
    }
    Ok(())
}

fn watch(mut target: Target, interval: u64, once: bool, with_thinking: bool) -> anyhow::Result<()> {
    if switched_off() {
        return Ok(());
    }
    let mut seen: HashMap<PathBuf, (u64, u64)> = HashMap::new();
    let mut known: HashMap<PathBuf, SessionRef> = HashMap::new();
    loop {
        for reference in &target.references {
            known.insert(reference.path.clone(), reference.clone());
        }
        let watched: Vec<SessionRef> = known.values().cloned().collect();
        let mut changed = Vec::new();
        for reference in &target.references {
            let signature = signature_of(&reference.path)?;
            if seen.get(&reference.path) != Some(&signature) {
                changed.push((reference.clone(), signature));
            }
        }
        match import_changed(&target, &watched, &changed, interval, with_thinking) {
            Ok(Import::Off) => {
                println!("capture is off for {}", target.project.slug);
                return Ok(());
            }
            Ok(Import::Done { sessions, events }) => {
                if !changed.is_empty() {
                    println!("watched: imported {sessions} sessions, {events} events");
                }
                seen.extend(
                    changed
                        .into_iter()
                        .map(|(reference, signature)| (reference.path, signature)),
                );
            }
            Err(error) => eprintln!("capture watch: {error}"),
        }
        if once {
            return Ok(());
        }
        std::thread::sleep(Duration::from_secs(interval));
        target.references = target
            .source
            .discover(std::slice::from_ref(&target.origin))?;
    }
}

fn import_changed(
    target: &Target,
    watched: &[SessionRef],
    changed: &[(SessionRef, (u64, u64))],
    interval: u64,
    with_thinking: bool,
) -> anyhow::Result<Import> {
    let _lock = if changed.is_empty() {
        None
    } else {
        Some(runtime::lock(target.root.clone())?)
    };
    let references: Vec<SessionRef> = changed
        .iter()
        .map(|(reference, _)| reference.clone())
        .collect();
    let fresh_for = i64::try_from(interval)
        .ok()
        .and_then(|interval| chrono::Duration::try_seconds(interval.saturating_add(FRESH_SECONDS)))
        .unwrap_or(chrono::Duration::MAX);
    with_service(&target.root, &target.store, Channel::Terminal, |service| {
        let imported = if references.is_empty() {
            match ProjectStore::get(&target.store, &target.project.id)?.capture {
                CapturePolicy::Off => Import::Off,
                _ => Import::Done {
                    sessions: 0,
                    events: 0,
                },
            }
        } else {
            service.import(&target.request(&references, with_thinking, false, true))?
        };
        if matches!(imported, Import::Off) {
            return Ok(imported);
        }
        for reference in &references {
            if let Some(mut session) = target.captured(reference)? {
                service.snapshot_turns(&mut session, TurnEnds::Confirmed, fresh_for)?;
            }
        }
        service.close_quiet_sessions(&target.project.id, target.source.name(), watched)?;
        Ok(imported)
    })
}

fn signature_of(path: &Path) -> anyhow::Result<(u64, u64)> {
    let metadata = fs::metadata(path)?;
    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |duration| duration.as_nanos() as u64);
    Ok((metadata.len(), modified))
}

fn changed_within(
    references: Vec<SessionRef>,
    days: Option<u32>,
) -> anyhow::Result<Vec<SessionRef>> {
    let Some(days) = days else {
        return Ok(references);
    };
    let window = Duration::from_secs(u64::from(days) * 86_400);
    let cutoff = SystemTime::now().checked_sub(window).unwrap_or(UNIX_EPOCH);
    let mut recent = Vec::new();
    for reference in references {
        if fs::metadata(&reference.path)?.modified()? >= cutoff {
            recent.push(reference);
        }
    }
    Ok(recent)
}

fn switched_off() -> bool {
    let off = env::var("FOLIO_CAPTURE").ok().as_deref() == Some("0");
    if off {
        println!("capture is off: FOLIO_CAPTURE=0");
    }
    off
}

pub fn import_from_hook(
    root: Option<PathBuf>,
    event: &str,
    payload: &serde_json::Value,
) -> anyhow::Result<()> {
    let text = |key: &str| payload.get(key).and_then(serde_json::Value::as_str);
    let transcript = text("transcript_path")
        .ok_or_else(|| anyhow::anyhow!("hook payload has no transcript_path"))?;
    let cwd = text("cwd").map(PathBuf::from);
    let root = workspace_root(root.or(cwd.clone()))?;
    let directory = match cwd {
        Some(cwd) => cwd,
        None => env::current_dir()?,
    };
    let selected = scope::select(&root, &directory)?.map(|selection| selection.project);
    if selected.is_none() && live_projects(&MarkdownStore::new(root.clone()))?.len() > 1 {
        bail!(Failure::rejected(
            "no default project; run `folio use PROJECT --here` in this folder"
        ));
    }
    let target = Target::find(
        Some(root),
        &ClaudeSource,
        Some(PathBuf::from(transcript)),
        selected,
    )?;
    let channel = if event == "pre-compact" {
        Channel::Unseen
    } else {
        Channel::HookMessage
    };
    let now = HookTime {
        ended_at: Utc::now(),
        snapshot: true,
    };
    import_transcript(&target, event, channel, now)
}

struct HookTime {
    ended_at: DateTime<Utc>,
    snapshot: bool,
}

fn answer(reply: serde_json::Value) {
    println!("{reply}");
}

fn rejected(reason: &str) -> anyhow::Error {
    answer(serde_json::json!({"status": "rejected", "reason": reason}));
    Failure::rejected(reason).into()
}

fn observe(root: Option<PathBuf>, event: &str) -> anyhow::Result<()> {
    let mut bytes = Vec::new();
    std::io::stdin()
        .take(observation::MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    let body = String::from_utf8_lossy(&bytes);
    let mut observation = Observation::parse(&body, event).map_err(|reason| rejected(&reason))?;
    let host = integrations::host(&observation.source_app)?
        .ok_or_else(|| rejected(&format!("unknown source_app {}", observation.source_app)))?;
    let skipped = |reason: &str| {
        answer(serde_json::json!({"status": "skipped", "reason": reason}));
        Ok(())
    };
    if hooks_off() {
        return skipped("capture disabled");
    }
    let root = root
        .or_else(|| {
            observation
                .project
                .ancestors()
                .find(|folder| folder.join("folio.toml").exists())
                .map(Path::to_path_buf)
        })
        .ok_or_else(|| rejected("no workspace above project: pass --root"))?;
    let store = MarkdownStore::new(root.clone());
    let Some(project) = hook_project(&root, &store, &observation.project)? else {
        return skipped("no project is bound to this folder");
    };
    if project.capture == CapturePolicy::Off {
        return skipped("capture is off for this project");
    }
    if is_other_session(capture_source(host.install.agent), &observation)? {
        return Err(rejected(OTHER_SESSION));
    }
    observation.bound_project = project.slug.to_string();
    observation.queued_at = Some(Utc::now());
    observation::enqueue(&root, &observation)?;
    observation::drain(&root, |waiting| capture_observation(&root, &store, waiting))?;
    answer(serde_json::json!({
        "status": "enqueued",
        "queued": observation::queued(&root),
    }));
    Ok(())
}

fn is_other_session(source: &dyn CaptureSource, observation: &Observation) -> DomainResult<bool> {
    let found = source.discover(std::slice::from_ref(&observation.transcript_path))?;
    Ok(found
        .iter()
        .any(|reference| reference.source_session_id != observation.session_id))
}

fn capture_observation(
    root: &Path,
    store: &MarkdownStore,
    observation: &Observation,
) -> anyhow::Result<Attempt> {
    let prompt = observation.is_prompt();
    let event = match observation.event.as_str() {
        "pre_compact" | "turn_end" if prompt => "pre-compact",
        _ if observation.ends_session() => "stop",
        _ => POST_TOOL,
    };
    let Some(host) = integrations::host(&observation.source_app)? else {
        return Ok(Attempt::Refused(format!(
            "unknown source_app {}",
            observation.source_app
        )));
    };
    if !observation.transcript_path.is_file() {
        bail!("the transcript is not there yet");
    }
    let source = capture_source(host.install.agent);
    if is_other_session(source, observation)? {
        return Ok(Attempt::Refused(OTHER_SESSION.to_string()));
    }
    let project = resolve_project(store, &observation.bound_project)?;
    if project.capture == CapturePolicy::Off {
        return Ok(Attempt::Done);
    }
    let target = Target::find(
        Some(root.to_path_buf()),
        source,
        Some(observation.transcript_path.clone()),
        Some(project.slug.to_string()),
    )?;
    let time = HookTime {
        ended_at: observation.queued_at.unwrap_or_else(Utc::now),
        snapshot: prompt,
    };
    import_transcript(&target, event, Channel::Terminal, time)?;
    Ok(Attempt::Done)
}

fn import_transcript(
    target: &Target,
    event: &str,
    channel: Channel,
    time: HookTime,
) -> anyhow::Result<()> {
    let _lock = if event == POST_TOOL {
        runtime::lock_within(target.root.clone(), Duration::from_secs(1))?
    } else {
        runtime::lock(target.root.clone())?
    };
    with_service(&target.root, &target.store, channel, |service| {
        let request = target.request(&target.references, false, false, true);
        if matches!(service.import(&request)?, Import::Off) || event == POST_TOOL {
            return Ok(());
        }
        let Some(mut session) = target
            .references
            .first()
            .map(|reference| target.captured(reference))
            .transpose()?
            .flatten()
        else {
            return Ok(());
        };
        if event == "stop" {
            session.finish(SessionStatus::Ended, time.ended_at);
            SessionStore::put(&target.store, &session)?;
            if time.snapshot {
                let fresh_for = chrono::Duration::seconds(FRESH_SECONDS);
                service.snapshot_turns(&mut session, TurnEnds::All, fresh_for)?;
            }
        } else {
            service.snapshot(&mut session)?;
        }
        Ok(())
    })
}

pub fn snapshot(root: &Path, store: &MarkdownStore, session: &mut Session) -> DomainResult<bool> {
    with_service(root, store, Channel::Terminal, |service| {
        service.snapshot(session)
    })
}

fn capture_source(agent: Agent) -> &'static dyn CaptureSource {
    match agent {
        Agent::Claude => &ClaudeSource,
        Agent::Codex => &CodexSource,
    }
}

struct GitWorkTree;

impl WorkTree for GitWorkTree {
    fn state(&self, directory: &str) -> Option<WorkTreeState> {
        if directory.is_empty() {
            return None;
        }
        let status = git_output(directory, &["status", "--porcelain=v1"]).ok()?;
        Some(WorkTreeState {
            head: git_output(directory, &["rev-parse", "HEAD"]).unwrap_or_default(),
            files: status
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(ToString::to_string)
                .collect(),
        })
    }
}

struct Tickets<'a> {
    store: &'a MarkdownStore,
}

impl TicketResolver for Tickets<'_> {
    fn ticket_for(&self, project: &Project, branch: &str) -> DomainResult<Option<Id>> {
        let failed = |error: anyhow::Error| match error.downcast::<DomainError>() {
            Ok(error) => error,
            Err(error) => DomainError::NotFound(format!("{error:#}")),
        };
        if let Ok(reference) = env::var("FOLIO_TICKET") {
            let ticket = resolve_ticket(self.store, project, &reference).map_err(failed)?;
            return Ok(Some(ticket.id));
        }
        let tickets = live_tickets(self.store, project).map_err(failed)?;
        Ok(match guess_ticket(tickets, branch) {
            Resolution::Found(ticket) => Some(ticket.id),
            Resolution::Several(_) | Resolution::Nothing => None,
        })
    }
}

struct GzipArchive<'a> {
    root: &'a Path,
}

impl GzipArchive<'_> {
    fn path(&self, agent: &str, source_session_id: &str) -> PathBuf {
        self.root.join(RAW).join(format!(
            "{}.jsonl.gz",
            session_storage_key(agent, source_session_id)
        ))
    }
}

impl RawArchive for GzipArchive<'_> {
    fn write(&self, agent: &str, source_session_id: &str, raw: &[u8]) -> DomainResult<()> {
        let save = || {
            fs::create_dir_all(self.root.join(RAW))?;
            let file = fs::File::create(self.path(agent, source_session_id))?;
            let mut encoder = GzEncoder::new(file, Compression::default());
            encoder.write_all(raw)?;
            encoder.finish().map(|_| ())
        };
        save().map_err(|error: std::io::Error| DomainError::Storage(error.to_string()))
    }

    fn remove(&self, agent: &str, source_session_id: &str) -> DomainResult<()> {
        match fs::remove_file(self.path(agent, source_session_id)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                Err(DomainError::Storage(error.to_string()))
            }
            _ => Ok(()),
        }
    }
}

fn status(root: Option<PathBuf>) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let store = MarkdownStore::new(root.clone());
    let mut sessions = 0usize;
    let mut events = 0usize;
    for project in live_projects(&store)? {
        for session in SessionStore::list(&store, &project.id)? {
            sessions += 1;
            events += session.event_count as usize;
        }
    }
    let (raw_files, raw_bytes) = raw_archive_stats(&root)?;
    output::capture_status(&crate::present::CaptureStatusView {
        queued: observation::queued(&root),
        failed: observation::given_up(&root),
        sessions,
        events,
        raw_files,
        raw_bytes,
    });
    Ok(())
}

pub fn raw_archive_stats(root: &Path) -> anyhow::Result<(usize, u64)> {
    let directory = root.join(RAW);
    if !directory.exists() {
        return Ok((0, 0));
    }
    let mut files = 0usize;
    let mut bytes = 0u64;
    for entry in fs::read_dir(directory).context("read capture archive")? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            files += 1;
            bytes += entry.metadata()?.len();
        }
    }
    Ok((files, bytes))
}

fn prune(root: Option<PathBuf>, before_days: u64, dry_run: bool) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    let directory = root.join(RAW);
    if !directory.exists() {
        println!("no raw capture archive");
        return Ok(());
    }
    let cutoff = SystemTime::now()
        .checked_sub(Duration::from_secs(before_days.saturating_mul(86_400)))
        .unwrap_or(UNIX_EPOCH);
    let mut files = 0usize;
    let mut bytes = 0u64;
    for entry in fs::read_dir(&directory)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let metadata = entry.metadata()?;
        if metadata.modified()? >= cutoff {
            continue;
        }
        files += 1;
        bytes += metadata.len();
        if !dry_run {
            fs::remove_file(entry.path())?;
        }
    }
    let verb = if dry_run { "would prune" } else { "pruned" };
    println!("{verb} {files} raw files ({bytes} bytes)");
    Ok(())
}
