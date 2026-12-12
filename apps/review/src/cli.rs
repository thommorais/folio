use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::{self, BufRead, Read, Write};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use anyhow::{Context, anyhow, bail};
use chrono::Utc;
use clap::{Args, Parser, Subcommand};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};

use crate::comments::{self, NewFile};
use crate::review::{self, Comment, DecisionPayload, Outcome, Review, Status};
use crate::snapshot::{self, DEFAULT_EXCLUDE};
use crate::store::{Event, Log, Store, StoreError};

pub const EXIT_ACCEPTED: i32 = 0;
pub const EXIT_OPEN: i32 = 1;
pub const EXIT_ERROR: i32 = 2;

const LOCAL_NOTE: &str = "Decisions are stored in a local file in this version. An agent with shell access can write to the review file.";

#[derive(Debug, thiserror::Error)]
pub enum VerifyError {
    #[error("folio-verify could not run: {0}")]
    CouldNotRun(String),
    #[error("folio-verify did not start: {0}")]
    DidNotStart(String),
}

pub type EditFn<'a> = Box<dyn FnMut(&Path) -> io::Result<()> + 'a>;

pub type VerifyFn<'a> = Box<dyn FnMut(&Path, &str) -> Result<Vec<u8>, VerifyError> + 'a>;

pub struct Env<'a> {
    pub tty: bool,
    pub inner: bool,
    pub stdin: Box<dyn BufRead + 'a>,
    pub verify: VerifyFn<'a>,
    pub new_id: Box<dyn FnMut() -> String + 'a>,
    pub notify: Box<dyn FnMut(&verify_events::Event) + 'a>,
    pub edit: EditFn<'a>,
}

#[derive(Debug)]
struct Exit(i32);

impl fmt::Display for Exit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "exit {}", self.0)
    }
}

impl std::error::Error for Exit {}

#[derive(Parser)]
#[command(
    name = "folio-review",
    about = "Review a change with two agents and a human decision"
)]
struct Cli {
    #[arg(long, global = true, default_value = ".", hide = true)]
    repo: PathBuf,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "Capture a snapshot, verify it with folio-verify, and open a review")]
    Start(StartArgs),
    #[command(about = "Record a finding, an assessment, a disposition or a sign-off from an agent")]
    Submit(SubmitArgs),
    #[command(about = "Show the review status and what it still needs. Exits 0 only when accepted")]
    Status(FormatArgs),
    #[command(about = "List the findings of a review")]
    Findings(FindingsArgs),
    #[command(
        about = "Show the line comments the human sent with a reject, all at once",
        long_about = "Show the reason and every line comment the human sent with a reject.\nRead them all before you change the code, then start a new review."
    )]
    Comments(FormatArgs),
    #[command(
        about = "Record the human decision on a review. Needs a terminal",
        long_about = "Record the human decision on the current snapshot of a review.\ndecide refuses to run without a terminal on stdin and stdout, and when\nFOLIO_REVIEW_INNER is 1. It shows what the review still needs, then asks\nyou to type the outcome to confirm.\n\nWith --comment and --outcome reject, it opens the diff in $VISUAL or\n$EDITOR first. Write a comment under a line, starting with \"> \". Every\ncomment is sent with the reject at once, and the agent reads them all with\nfolio-review comments."
    )]
    Decide(DecideArgs),
    #[command(about = "Claude Code hooks of the folio-review plugin")]
    Hook {
        #[command(subcommand)]
        hook: HookCommands,
    },
}

#[derive(Subcommand)]
enum HookCommands {
    #[command(
        name = "pre-tool-use",
        about = "Deny a Bash call that runs folio-review decide"
    )]
    PreToolUse,
}

#[derive(Args)]
struct StartArgs {
    #[arg(long, help = "commit the change starts from")]
    base: String,
    #[arg(long, default_value = "", help = "one line: what the change does")]
    goal: String,
    #[arg(
        long,
        default_value = "",
        conflicts_with = "plan",
        help = "folio ticket the review belongs to"
    )]
    ticket: String,
    #[arg(long, default_value = "", help = "folio plan the review belongs to")]
    plan: String,
}

#[derive(Args)]
struct SubmitArgs {
    review: String,
    #[arg(long = "as", help = "the agent that submits: a or b")]
    actor: String,
    #[arg(
        long,
        help = "JSON file with {\"action\": ..., \"payload\": ...}; - reads stdin"
    )]
    file: String,
    #[arg(
        long,
        allow_negative_numbers = true,
        help = "the revision you read; the submission is refused if the review moved on"
    )]
    expected_revision: i64,
    #[arg(
        long,
        default_value = "",
        help = "idempotency key; defaults to a hash of the submission"
    )]
    key: String,
}

#[derive(Args)]
struct FormatArgs {
    review: String,
    #[arg(long, default_value = "text", help = "text or json")]
    format: String,
}

#[derive(Args)]
struct FindingsArgs {
    review: String,
    #[arg(long, default_value = "text", help = "text or json")]
    format: String,
    #[arg(
        long,
        value_delimiter = ',',
        help = "only these states: open, disputed, fixed, dismissed, accepted_risk, obsolete"
    )]
    state: Vec<String>,
}

#[derive(Args)]
struct DecideArgs {
    review: String,
    #[arg(long, help = "accept, reject or cancel")]
    outcome: String,
    #[arg(
        long,
        default_value = "",
        help = "why; needed for an override, a cancel, and a rejection without line comments"
    )]
    reason: String,
    #[arg(
        long,
        help = "open the diff in $EDITOR to comment on lines; every comment is sent with the reject"
    )]
    comment: bool,
}

pub fn run(args: &[String], env: &mut Env, stdout: &mut dyn Write, stderr: &mut dyn Write) -> i32 {
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(err) => {
            let code = err.exit_code();
            let text = err.render().to_string();
            let _ = if err.use_stderr() {
                write!(stderr, "{text}")
            } else {
                write!(stdout, "{text}")
            };
            return if code == 0 { EXIT_ACCEPTED } else { EXIT_ERROR };
        }
    };
    match dispatch(cli, env, stdout) {
        Ok(()) => EXIT_ACCEPTED,
        Err(err) => {
            if let Some(Exit(code)) = err.downcast_ref::<Exit>() {
                return *code;
            }
            let _ = writeln!(stderr, "folio-review: {err:#}");
            EXIT_ERROR
        }
    }
}

fn dispatch(cli: Cli, env: &mut Env, out: &mut dyn Write) -> anyhow::Result<()> {
    let repo = cli.repo.as_path();
    match cli.command {
        Commands::Start(args) => start(repo, args, env, out),
        Commands::Submit(args) => submit(repo, args, env, out),
        Commands::Status(args) => status(repo, args, out),
        Commands::Findings(args) => findings(repo, args, out),
        Commands::Comments(args) => comments_command(repo, args, out),
        Commands::Decide(args) => decide(repo, args, env, out),
        Commands::Hook {
            hook: HookCommands::PreToolUse,
        } => pre_tool_use(env, out),
    }
}

struct Location {
    dir: PathBuf,
}

fn locate(repo: &Path) -> anyhow::Result<Location> {
    let out = Command::new("git")
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .current_dir(repo)
        .output()
        .ok()
        .filter(|out| out.status.success())
        .ok_or_else(|| anyhow!("{} is not a git repository", repo.display()))?;
    let common = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Ok(Location {
        dir: PathBuf::from(common).join("folio-review"),
    })
}

static VALID_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^rv_[a-z0-9]+$").unwrap());

impl Location {
    fn store(&self, id: &str) -> anyhow::Result<Store> {
        if !VALID_ID.is_match(id) {
            bail!("{id:?} is not a review id");
        }
        Ok(Store::open(self.dir.join(format!("{id}.ndjson"))))
    }
}

fn load(repo: &Path, id: &str) -> anyhow::Result<(Store, Log, Review)> {
    let store = locate(repo)?.store(id)?;
    let log = store.read()?;
    if log.events.is_empty() {
        bail!("review {id} does not exist in this repository");
    }
    let review = Review::fold(&log.events)?;
    Ok((store, log, review))
}

fn record(
    store: &Store,
    review: &Review,
    key: &str,
    actor: &str,
    action: &str,
    payload: Box<RawValue>,
) -> anyhow::Result<Event> {
    let event = Event {
        seq: review.revision + 1,
        key: key.into(),
        actor: actor.into(),
        action: action.into(),
        expected_revision: review.revision,
        payload: Some(payload),
        ..Event::default()
    };
    review.check(&event)?;
    Ok(store.append(event)?)
}

fn raw<T: Serialize>(payload: &T) -> anyhow::Result<Box<RawValue>> {
    Ok(serde_json::value::to_raw_value(payload)?)
}

fn compact(payload: &RawValue) -> anyhow::Result<Box<RawValue>> {
    let mut out = String::with_capacity(payload.get().len());
    let (mut in_string, mut escaped) = (false, false);
    for c in payload.get().chars() {
        if in_string {
            out.push(c);
            match (escaped, c) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '"') => in_string = false,
                _ => {}
            }
        } else if c == '"' {
            in_string = true;
            out.push(c);
        } else if !c.is_ascii_whitespace() {
            out.push(c);
        }
    }
    Ok(RawValue::from_string(out)?)
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Labeled {
    name: String,
    package: String,
}

impl Labeled {
    fn label(&self) -> String {
        if self.package.is_empty() {
            self.name.clone()
        } else {
            format!("{}:{}", self.package, self.name)
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct VerifyReport {
    passed: Vec<String>,
    failures: Vec<Labeled>,
    not_configured: Vec<String>,
    skipped: Vec<Labeled>,
}

impl VerifyReport {
    fn verified(&self, snapshot: &str) -> review::VerifiedPayload {
        let mut payload = review::VerifiedPayload {
            snapshot: snapshot.into(),
            ..review::VerifiedPayload::default()
        };
        for name in &self.passed {
            payload.checks.insert(name.clone(), "pass".into());
            payload.required.push(name.clone());
        }
        for failure in &self.failures {
            payload.checks.insert(failure.label(), "fail".into());
            payload.required.push(failure.label());
        }
        for name in &self.not_configured {
            payload.checks.insert(name.clone(), "not_configured".into());
        }
        for skipped in &self.skipped {
            payload.checks.insert(skipped.label(), "skipped".into());
        }
        payload.required.sort();
        payload
    }
}

fn start(repo: &Path, args: StartArgs, env: &mut Env, out: &mut dyn Write) -> anyhow::Result<()> {
    let location = locate(repo)?;
    let before = snapshot::capture(repo, &args.base, DEFAULT_EXCLUDE)?;
    let report = (env.verify)(repo, &args.goal)?;
    let after = snapshot::capture(repo, &args.base, DEFAULT_EXCLUDE)?;
    if after.id() != before.id() {
        bail!(
            "the code changed while folio-verify ran ({} became {}). Start the review again",
            before.id(),
            after.id()
        );
    }
    let parsed: VerifyReport =
        serde_json::from_slice(&report).context("the folio-verify report is not valid JSON")?;

    let id = (env.new_id)();
    let snap = before.id();
    let report_path = location.dir.join(&id).join(format!("verify-{snap}.json"));
    if let Some(parent) = report_path.parent() {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(parent)?;
    }
    write_private(&report_path, &report)?;
    let store = location.store(&id)?;

    let steps = [
        (
            "start".to_string(),
            review::STARTED,
            raw(&review::StartedPayload {
                snapshot: snap.clone(),
                base: before.base.clone(),
                head: before.head.clone(),
                excluded: before.excluded.clone(),
                goal: args.goal,
                ticket: args.ticket,
                plan: args.plan,
            })?,
        ),
        (
            format!("verify:{snap}"),
            review::VERIFIED,
            raw(&parsed.verified(&snap))?,
        ),
        (
            format!("evidence:{snap}"),
            review::EVIDENCED,
            raw(&review::Evidence {
                id: format!("ev_verify_{snap}"),
                snapshot: snap.clone(),
                kind: "verify_run".into(),
                reference: report_path.display().to_string(),
            })?,
        ),
    ];
    let mut current = Review::default();
    for (key, action, payload) in steps {
        record(&store, &current, &key, review::TOOL, action, payload)?;
        current = Review::fold(&store.read()?.events)?;
    }
    announce(repo, &id, env);
    let (status, _) = current.status(&snap);
    write!(out, "{id}\nsnapshot: {snap}\nstatus: {status}\n")?;
    Ok(())
}

fn write_private(path: &Path, data: &[u8]) -> io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?
        .write_all(data)
}

#[derive(Deserialize)]
struct Submission {
    #[serde(default)]
    action: String,
    payload: Option<Box<RawValue>>,
}

fn submit(repo: &Path, args: SubmitArgs, env: &mut Env, out: &mut dyn Write) -> anyhow::Result<()> {
    let actor = match args.actor.as_str() {
        "a" => review::AGENT_A,
        "b" => review::AGENT_B,
        _ => bail!("--as must be a or b"),
    };
    let data = if args.file == "-" {
        let mut data = Vec::new();
        env.stdin.read_to_end(&mut data)?;
        data
    } else {
        fs::read(&args.file).with_context(|| format!("open {}", args.file))?
    };
    let submission: Submission =
        serde_json::from_slice(&data).context("the submission is not valid JSON")?;
    if submission.action == review::DECIDED {
        bail!("an agent cannot record a decision. The human runs folio-review decide");
    }
    let payload_text = submission.payload.as_deref().map_or("", RawValue::get);
    let key = if args.key.is_empty() {
        let mut hasher = Sha256::new();
        hasher.update(format!("{actor}\0{}\0", submission.action));
        hasher.update(payload_text);
        let sum = hasher.finalize();
        format!("submit:{}", hex(&sum[..8]))
    } else {
        args.key
    };
    let (store, log, current) = load(repo, &args.review)?;
    let seq = match log.find(&key) {
        Some(event) => event.seq,
        None => {
            if args.expected_revision != current.revision as i64 {
                return Err(StoreError::Stale {
                    expected: args.expected_revision.max(0) as u64,
                    current: current.revision,
                }
                .into());
            }
            let payload = match &submission.payload {
                Some(payload) => compact(payload)?,
                None => RawValue::from_string("null".into())?,
            };
            let event = record(&store, &current, &key, actor, &submission.action, payload)?;
            announce(repo, &args.review, env);
            event.seq
        }
    };
    write!(out, "{seq}\nrevision: {seq}\n")?;
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Serialize)]
struct StatusReport {
    id: String,
    status: Status,
    revision: u64,
    snapshot: String,
    live_snapshot: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    reasons: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    not_configured: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    excluded: Vec<String>,
    notes: Vec<String>,
}

fn status(repo: &Path, args: FormatArgs, out: &mut dyn Write) -> anyhow::Result<()> {
    let (_, log, current) = load(repo, &args.review)?;
    let live = snapshot::capture(repo, &current.start.base, DEFAULT_EXCLUDE)?.id();
    let (status, reasons) = current.status(&live);
    let mut notes = vec![LOCAL_NOTE.to_string()];
    if log.truncated {
        notes.push("The last line of the review file was cut off and is ignored.".into());
    }
    let report = StatusReport {
        id: args.review,
        status,
        revision: current.revision,
        snapshot: current.snapshot.clone(),
        live_snapshot: live,
        reasons,
        not_configured: current
            .verification
            .iter()
            .flat_map(|v| v.checks.iter())
            .filter(|(_, state)| *state == "not_configured")
            .map(|(name, _)| name.clone())
            .collect(),
        excluded: current.start.excluded.clone(),
        notes,
    };
    print(out, &args.format, &report, |w| {
        writeln!(
            w,
            "{}  {}  revision {}",
            report.id, report.status, report.revision
        )?;
        writeln!(w, "snapshot: {}", report.snapshot)?;
        if report.live_snapshot != report.snapshot {
            writeln!(w, "live snapshot: {}", report.live_snapshot)?;
        }
        for reason in &report.reasons {
            writeln!(w, "- {reason}")?;
        }
        if !report.not_configured.is_empty() {
            writeln!(w, "not configured: {}", report.not_configured.join(", "))?;
        }
        if !report.excluded.is_empty() {
            writeln!(w, "excluded: {}", report.excluded.join(", "))?;
        }
        for note in &report.notes {
            writeln!(w, "note: {note}")?;
        }
        Ok(())
    })?;
    if status.is_accepted() {
        Ok(())
    } else {
        Err(Exit(EXIT_OPEN).into())
    }
}

#[derive(Serialize)]
struct FindingRow {
    id: String,
    state: String,
    severity: String,
    category: String,
    location: String,
    claim: String,
    author: String,
    stances: BTreeMap<String, review::Stance>,
}

fn findings(repo: &Path, args: FindingsArgs, out: &mut dyn Write) -> anyhow::Result<()> {
    let (_, _, current) = load(repo, &args.review)?;
    let rows: Vec<FindingRow> = current
        .findings
        .iter()
        .filter(|f| args.state.is_empty() || args.state.iter().any(|s| s == f.state()))
        .map(|f| FindingRow {
            id: f.id.clone(),
            state: f.state().into(),
            severity: f.severity.clone(),
            category: f.category.clone(),
            location: if f.location.line > 0 {
                format!("{}:{}", f.location.file, f.location.line)
            } else {
                f.location.file.clone()
            },
            claim: f.claim.clone(),
            author: f.author.clone(),
            stances: f.stances.clone(),
        })
        .collect();
    print(out, &args.format, &rows, |w| {
        if rows.is_empty() {
            return writeln!(w, "no findings");
        }
        let mut table = vec![["ID", "STATE", "SEVERITY", "LOCATION", "CLAIM"].map(String::from)];
        table.extend(rows.iter().map(|r| {
            [&r.id, &r.state, &r.severity, &r.location, &r.claim].map(|cell| cell.clone())
        }));
        write_table(w, &table)
    })
}

fn write_table<const N: usize>(w: &mut dyn Write, table: &[[String; N]]) -> io::Result<()> {
    let mut widths = [0; N];
    for row in table {
        for (i, cell) in row.iter().enumerate().take(N - 1) {
            widths[i] = widths[i].max(cell.chars().count());
        }
    }
    for row in table {
        let mut line = String::new();
        for (i, cell) in row.iter().enumerate() {
            line.push_str(cell);
            if i + 1 < N {
                line.push_str(&" ".repeat(widths[i] - cell.chars().count() + 2));
            }
        }
        writeln!(w, "{line}")?;
    }
    Ok(())
}

fn print<T: Serialize>(
    out: &mut dyn Write,
    format: &str,
    value: &T,
    text: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> anyhow::Result<()> {
    match format {
        "json" => {
            serde_json::to_writer(&mut *out, value)?;
            writeln!(out)?;
        }
        "text" => text(out)?,
        other => bail!("--format must be text or json, not {other:?}"),
    }
    Ok(())
}

#[derive(Serialize)]
struct CommentsReport {
    #[serde(skip_serializing_if = "String::is_empty")]
    reason: String,
    comments: Vec<Comment>,
}

fn comments_command(repo: &Path, args: FormatArgs, out: &mut dyn Write) -> anyhow::Result<()> {
    let (_, _, current) = load(repo, &args.review)?;
    let report = match &current.decision {
        Some(decision) if decision.outcome == Outcome::Reject => CommentsReport {
            reason: decision.reason.clone(),
            comments: decision.comments.clone(),
        },
        _ => CommentsReport {
            reason: String::new(),
            comments: Vec::new(),
        },
    };
    print(out, &args.format, &report, |w| {
        if report.comments.is_empty() {
            return writeln!(w, "no line comments on {}", args.review);
        }
        if !report.reason.is_empty() {
            write!(w, "{}\n\n", report.reason)?;
        }
        for (i, comment) in report.comments.iter().enumerate() {
            if i > 0 {
                writeln!(w)?;
            }
            let (where_, mark) = if comment.side == "old" {
                (
                    format!("{}:{} (removed line)", comment.file, comment.line),
                    "-",
                )
            } else {
                (format!("{}:{}", comment.file, comment.line), "+")
            };
            writeln!(w, "{where_}")?;
            if !comment.code.is_empty() {
                writeln!(w, "  {mark} {}", comment.code)?;
            }
            for line in comment.text.split('\n') {
                writeln!(w, "  {line}")?;
            }
        }
        Ok(())
    })
}

fn count_comments(n: usize) -> String {
    if n == 1 {
        "1 line comment".into()
    } else {
        format!("{n} line comments")
    }
}

fn decide(repo: &Path, args: DecideArgs, env: &mut Env, out: &mut dyn Write) -> anyhow::Result<()> {
    if env.inner {
        bail!("decide does not run when FOLIO_REVIEW_INNER is 1. Only the human decides");
    }
    if !env.tty {
        bail!("decide needs a terminal on stdin and stdout. Run it yourself, not through an agent");
    }
    let outcome: Outcome = serde_json::from_value(serde_json::Value::String(args.outcome.clone()))
        .map_err(|_| anyhow!("outcome {:?} is not known", args.outcome))?;
    if args.comment && outcome != Outcome::Reject {
        bail!("--comment records a reject. Pass --outcome reject");
    }
    let (store, _, current) = load(repo, &args.review)?;
    let live = snapshot::capture(repo, &current.start.base, DEFAULT_EXCLUDE)?;
    if live.id() != current.snapshot {
        bail!(
            "the code changed since snapshot {} (now {}). Start a new review",
            current.snapshot,
            live.id()
        );
    }
    let mut payload = DecisionPayload {
        snapshot: current.snapshot.clone(),
        outcome,
        reason: args.reason.clone(),
        comments: Vec::new(),
        by: username(),
    };
    if args.comment {
        payload.comments = write_comments(repo, &current, &live, env)?;
        if payload.comments.is_empty() && args.reason.is_empty() {
            bail!("no line comment was written, so nothing was recorded");
        }
    }

    let (status, reasons) = current.status(&live.id());
    writeln!(
        out,
        "{}  {status}  revision {}",
        args.review, current.revision
    )?;
    writeln!(out, "snapshot: {}", current.snapshot)?;
    for reason in &reasons {
        writeln!(out, "- {reason}")?;
    }
    if args.comment {
        writeln!(out, "{} to send", count_comments(payload.comments.len()))?;
    }
    write!(out, "Type {} to record this decision: ", args.outcome)?;
    out.flush()?;
    let mut answer = String::new();
    env.stdin.read_line(&mut answer)?;
    if answer.trim() != args.outcome {
        bail!("the confirmation did not match, so nothing was recorded");
    }

    let key = format!("decide:{}:{}", current.snapshot, args.outcome);
    record(
        &store,
        &current,
        &key,
        review::HUMAN,
        review::DECIDED,
        raw(&payload)?,
    )?;
    announce(repo, &args.review, env);
    let (_, _, current) = load(repo, &args.review)?;
    let (status, reasons) = current.status(&live.id());
    writeln!(out, "\nrecorded: {status}")?;
    for reason in &reasons {
        writeln!(out, "- {reason}")?;
    }
    Ok(())
}

fn username() -> String {
    ["USER", "LOGNAME"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()))
        .unwrap_or_default()
}

fn write_comments(
    repo: &Path,
    current: &Review,
    live: &snapshot::Snapshot,
    env: &mut Env,
) -> anyhow::Result<Vec<Comment>> {
    let diff = snapshot::diff(repo, &current.start.base, DEFAULT_EXCLUDE)?;
    let top = snapshot::toplevel(repo)?;
    let untracked = live
        .untracked
        .iter()
        .map(|file| {
            Ok(NewFile {
                path: file.path.clone(),
                content: String::from_utf8_lossy(&fs::read(top.join(&file.path))?).into_owned(),
            })
        })
        .collect::<io::Result<Vec<_>>>()?;

    let buffer = tempfile::Builder::new()
        .prefix("folio-review-")
        .suffix(".diff")
        .tempfile()?;
    fs::write(
        buffer.path(),
        comments::render(&String::from_utf8_lossy(&diff), &untracked),
    )?;
    (env.edit)(buffer.path()).context("the editor failed")?;
    Ok(comments::parse(&fs::read_to_string(buffer.path())?)?)
}

static DECIDE_CALL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(^|[\s/;&|(`])folio-review\b[^;&|\n]*?\bdecide\b").unwrap());

#[derive(Deserialize, Default)]
#[serde(default)]
struct HookEvent {
    tool_name: String,
    tool_input: HookInput,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct HookInput {
    command: String,
}

fn pre_tool_use(env: &mut Env, out: &mut dyn Write) -> anyhow::Result<()> {
    let mut data = Vec::new();
    env.stdin.read_to_end(&mut data)?;
    let Ok(event) = serde_json::from_slice::<HookEvent>(&data) else {
        return Ok(());
    };
    if event.tool_name != "Bash" {
        return Ok(());
    }
    let unquoted = event.tool_input.command.replace(['"', '\''], "");
    if !DECIDE_CALL.is_match(&unquoted) {
        return Ok(());
    }
    let reply = serde_json::json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": "Only the human runs folio-review decide. Tell the user the review is ready for their decision and give them the command.",
        }
    });
    serde_json::to_writer(&mut *out, &reply)?;
    writeln!(out)?;
    Ok(())
}

fn git_line(dir: &Path, args: &[&str]) -> String {
    Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .unwrap_or_default()
}

fn announce(repo: &Path, id: &str, env: &mut Env) {
    let Ok((_, _, current)) = load(repo, id) else {
        return;
    };
    let top = git_line(repo, &["rev-parse", "--show-toplevel"]);
    let mut key = git_line(repo, &["config", "--get", "remote.origin.url"]);
    if key.is_empty() {
        key = top.clone();
    }
    let (status, _) = current.status(&current.snapshot);
    let mut event =
        verify_events::Event::new(verify_events::EventType::ReviewChanged, "", Utc::now());
    event.review = Some(verify_events::Review {
        id: id.into(),
        repo: key,
        dir: top,
        goal: current.start.goal.clone(),
        status: status.as_str().into(),
    });
    (env.notify)(&event);
}
