use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use clap::error::ErrorKind;
use clap::{Args, Parser, Subcommand};
use serde::Deserialize;
use verify_events::{Check, Judgment, Outcome, Status};

use crate::check::{self, Observer};
use crate::detect;
use crate::fallow;
use crate::folio::{self, Evidence, Ran, Target};
use crate::guard;
use crate::identity;
use crate::live::Session;
use crate::llm::{Backend, ExcerptRequest, JudgeRequest, ProposeRequest};
use crate::plan::{self, Options, Step};
use crate::plugin::FILES;
use crate::profile::{self, Check as Kind, OVERRIDE_FILE};
use crate::propose;
use crate::report::{Desktop, Mode, Report, Selection, described};
use crate::runner::Cancel;
use crate::runs::{self, LATEST, Runs, SavedRun, Since};
use crate::setup;
use crate::ui::{self, Browser};
use crate::workspace::{Pick, Workspace};

pub type BackendFactory = Box<dyn Fn(&Path) -> Box<dyn Backend> + Send + Sync>;
pub type BrowserFactory = Box<dyn Fn(&Path) -> Box<dyn Browser> + Send + Sync>;
pub type FolioRunner = Box<dyn Fn(&[String], &str) -> io::Result<Ran> + Send + Sync>;

pub struct Env {
    pub tty: bool,
    pub inner: bool,
    pub stdin: Box<dyn Read>,
    pub backend: BackendFactory,
    pub browser: BrowserFactory,
    pub cache_dir: Option<PathBuf>,
    pub runs_dir: Option<PathBuf>,
    pub folio: FolioRunner,
    pub socket: Result<PathBuf, String>,
    pub plugin_dir: Option<PathBuf>,
    pub settings: Option<PathBuf>,
    pub cancel: Cancel,
}

const MAX_NAMED_FILES: usize = 20;

const NO_DATA_DIR: &str = "cannot find the user data folder";

const LONG: &str = "Verify a change with the repo's own tooling and report measured results.

Checks come only from what the repo declares: package.json scripts, Makefile
and justfile targets, and tool configs. A check the repo does not configure is
reported as not_configured.

Model calls are disabled by default. --interpret adds failure explanations,
--judge-ui adds a visual judgment when --goal is set, and --propose asks for
commands for checks that are not configured. None changes the measured verdict.

At the root of a pnpm or npm workspace, folio-verify also checks each
workspace package that holds a changed file, and each package that depends
on one of them through package.json or a local go.mod replace. Each package
uses its own scripts, configs and .verify.yaml, and its checks carry its
path in package.

Without --base or --all, the changed files are the staged, unstaged and
untracked files. --base <ref> also counts the commits since the merge base of
<ref> and HEAD, so the selection is the same before and after you commit. The
checks always run on the checked-out files. --all selects every package. A
changed lockfile or shared config file at the root also selects every package.
A deleted or renamed file counts for the package that held it.

A .verify.yaml in the repo overrides what is discovered. A string command runs
through sh -c; a list runs as given. paths: true lets --changed-only pass the
changed files to a list command. skip: true turns a check off.

  checks:
    lint:
      run: make check
    types:
      run: [pnpm, exec, tsc, --noEmit]
    test:
      skip: true
  ui:
    dev_server: pnpm dev
    url: http://localhost:5173

The ui block turns on the UI check. If nothing answers at url, folio-verify
starts dev_server, waits for url, and opens it in Chrome through Playwright:
the repo's own Playwright, or playwright-core installed once into the user
cache. The check fails when url does not answer, answers 4xx or 5xx, or the
page throws an uncaught error. With --judge-ui and --goal, the installed Claude
Code reads the screenshot and writes what it sees in judgment.

--propose asks the installed Claude Code to read the repo with read-only tools
and propose a command for each check that is not configured. Each proposal
cites the files and lines it is based on, and goes in judgment with a
.verify.yaml snippet. Nothing runs or is written until you confirm it.
--write-proposals also adds the proposals to .verify.yaml, and keeps every
check the file already configures.

--test <file> runs only the test check, on one test file, in the workspace
package that holds the file. A _test.go file runs go test on its Go package.
Other files go to the test command of the package when it takes a file: a
vitest or jest script or config, or a .verify.yaml test check with paths: true.

When the repo declares fallow, by a config file or a package.json dependency,
and a file that fallow reads changed, a run that includes the lint check also
runs fallow audit against HEAD, or against the merge base with --base. Its new and worsened findings go in commentary.
They never change the exit code.

--ticket or --plan writes a summary of the run as a work log on that folio
record, through the installed folio CLI and its login. --folio-project picks
the project; without it the folio CLI uses its own selection. A folio failure
becomes a note and never changes the exit code.

The JSON report is compact: the passed, not configured and skipped checks by
name, and every field only for a failed check. --full gives the full report.
selection gives the packages, the reason for each one, and the packages that
were left out. complete is true only when every requested check ran on the
selection. A run with no failed check can still be incomplete.

output keeps the last lines of a failed check. When output_cut is true,
diagnostics gives the failures found in the complete output, wherever they
were: the test or rule, the file and line, the message, and a stable id.
Known formats are cargo test, rustc, clippy, go test, go vet, golangci-lint,
tsc, vitest, jest, eslint and oxlint. For other tools the parser is fallback,
and diagnostics gives lines that look like errors. diagnostics_note says what
was shortened, left out or not recognized. It never changes the exit code.

Each run is saved on this computer, up to the last 200 for each repository and
the last 50 --test runs that passed. run_id names it.
folio-verify runs lists the saved runs of the folder, and folio-verify show
<run> gives one again with the failures found in it. Neither runs a check.
current is true when the files of the repository, committed or not, and the
versions of the tools are the same as in that run. changed_files and
changed_tools name what is different. A commit of the same files keeps a run
current. Ignored files do not count.
folio-verify send <run> writes the run log of a saved run on its ticket or
plan, for when folio was not available. A run is never written there twice.

outcome is passed, failed, incomplete, cancelled or error. required in
.verify.yaml lists the checks that must run, such as [types, lint, test]. A
package without its own list uses the list of the root. A run without one of
them is incomplete, and missing_required names it. A check that is not in the
list can be left out. Without a list, every requested check must run.

Exit codes: 0 no check failed, 1 a check failed or the run was stopped, 2 verify could not run.";

const PLUGIN_INSTALL_LONG: &str =
    "Write the Claude Code plugin that ships with this binary to the user config
folder, and add that folder to CLAUDE_CODE_PLUGIN_DIRS in the env block of the
Claude Code settings ($CLAUDE_CONFIG_DIR/settings.json, else
~/.claude/settings.json). Run it again after you update folio-verify.";

const HOOK_LONG: &str =
    "Read a Claude Code PreToolUse event on stdin. When the event is a Bash call
that runs a lint, type, test or security check, print a deny decision that names
the folio-verify command to run. Print nothing for every other event, and when
FOLIO_VERIFY_INNER is 1.";

#[derive(Parser)]
#[command(
    name = "folio-verify",
    about = "Verify a change with the repo's own tooling",
    long_about = LONG,
    args_conflicts_with_subcommands = true,
    disable_help_subcommand = true
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
    #[command(flatten)]
    verify: VerifyArgs,
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "List the saved runs of a folder, newest first")]
    Runs(RunsArgs),
    #[command(about = "Show a saved run again, or one failure of it, without running a check")]
    Show(ShowArgs),
    #[command(about = "Write the run log of a saved run on a folio ticket or plan, once")]
    Send(SendArgs),
    #[command(about = "Manage the folio-verify Claude Code plugin")]
    Plugin {
        #[command(subcommand)]
        action: PluginAction,
    },
    #[command(about = "Claude Code hooks of the folio-verify plugin")]
    Hook {
        #[command(subcommand)]
        hook: HookKind,
    },
}

#[derive(Subcommand)]
enum PluginAction {
    #[command(
        about = "Write the Claude Code plugin and load it in every new session",
        long_about = PLUGIN_INSTALL_LONG
    )]
    Install,
}

#[derive(Subcommand)]
enum HookKind {
    #[command(
        about = "Deny a Bash call that runs a check, and name the folio-verify command to run",
        long_about = HOOK_LONG
    )]
    PreToolUse,
}

#[derive(Args)]
struct RunsArgs {
    #[arg(long, default_value = ".", help = "the folder that the runs checked")]
    repo: PathBuf,
    #[arg(long, default_value_t = 20, help = "the most runs to list")]
    limit: usize,
    #[arg(long, value_parser = ["json", "text"], help = "json or text (default text on a terminal, json otherwise)")]
    format: Option<String>,
}

#[derive(Args)]
struct ShowArgs {
    #[arg(default_value = LATEST, help = "a run id, the start of one, or latest")]
    run: String,
    #[arg(long, default_value = ".", help = "the folder that latest looks at")]
    repo: PathBuf,
    #[arg(
        long,
        value_name = "ID",
        help = "show only the failure with this diagnostic id, with its longer message"
    )]
    diagnostic: Option<String>,
    #[arg(long, value_parser = ["json", "text"], help = "json or text (default text on a terminal, json otherwise)")]
    format: Option<String>,
}

#[derive(Args)]
struct SendArgs {
    #[arg(default_value = LATEST, help = "a run id, the start of one, or latest")]
    run: String,
    #[arg(long, default_value = ".", help = "the folder that latest looks at")]
    repo: PathBuf,
    #[arg(
        long,
        default_value = "",
        hide_default_value = true,
        conflicts_with = "plan",
        help = "the folio ticket (default: the one the run was for)"
    )]
    ticket: String,
    #[arg(
        long,
        default_value = "",
        hide_default_value = true,
        help = "the folio plan (default: the one the run was for)"
    )]
    plan: String,
    #[arg(
        long,
        default_value = "",
        hide_default_value = true,
        help = "the folio project of the ticket or plan"
    )]
    folio_project: String,
}

#[derive(Args)]
struct VerifyArgs {
    #[arg(long, default_value = ".", help = "path to the repo")]
    repo: PathBuf,
    #[arg(long, default_value = "", help = "short description of what was built")]
    goal: String,
    #[arg(
        long,
        default_value = "",
        help = "comma list of checks to run: types, lint, test, ui, security"
    )]
    scope: String,
    #[arg(long, default_value = "", help = "comma list of checks to leave out")]
    skip: String,
    #[arg(
        long,
        help = "limit checks to changed files where the repo's tool takes file paths"
    )]
    changed_only: bool,
    #[arg(
        long,
        value_name = "REF",
        help = "select from the changes since the merge base of this ref and HEAD, with uncommitted files"
    )]
    base: Option<String>,
    #[arg(long, help = "select every workspace package")]
    all: bool,
    #[arg(
        long = "test",
        default_value = "",
        help = "run only the test check, on this one test file"
    )]
    test_file: String,
    #[arg(long, default_value = "10m", value_parser = parse_duration, help = "timeout for each check")]
    timeout: Duration,
    #[arg(
        long,
        help = "json or text (default text on a terminal, json otherwise)"
    )]
    format: Option<String>,
    #[arg(
        long,
        help = "with --format json, give every field of every check, not only the failures"
    )]
    full: bool,
    #[arg(long, help = "do not stream progress to the folio desktop app")]
    no_desktop: bool,
    #[arg(long, help = "reject options that request model calls")]
    no_model: bool,
    #[arg(long, help = "ask the model to explain failed checks")]
    interpret: bool,
    #[arg(long, help = "ask the model to judge the UI screenshot against --goal")]
    judge_ui: bool,
    #[arg(
        long,
        help = "ask the model to read the repo and propose commands for checks that are not configured"
    )]
    propose: bool,
    #[arg(
        long,
        default_value = "",
        help = "write the run log to this folio ticket"
    )]
    ticket: String,
    #[arg(
        long,
        default_value = "",
        help = "write the run log to this folio plan"
    )]
    plan: String,
    #[arg(
        long,
        default_value = "",
        help = "folio project for --ticket or --plan (default: the folio CLI's selection)"
    )]
    folio_project: String,
    #[arg(
        long,
        help = "like --propose, and also write the proposals to .verify.yaml"
    )]
    write_proposals: bool,
}

pub fn parse_duration(text: &str) -> Result<Duration, String> {
    let invalid = || format!("invalid duration {text:?}");
    if text == "0" {
        return Ok(Duration::ZERO);
    }
    let mut rest = text;
    let mut total = 0f64;
    if rest.is_empty() {
        return Err(invalid());
    }
    while !rest.is_empty() {
        let number_len = rest
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .ok_or_else(invalid)?;
        let number: f64 = rest[..number_len].parse().map_err(|_| invalid())?;
        rest = &rest[number_len..];
        let unit_len = rest
            .find(|c: char| c.is_ascii_digit() || c == '.')
            .unwrap_or(rest.len());
        let nanos = match &rest[..unit_len] {
            "ns" => 1.0,
            "us" | "µs" | "μs" => 1e3,
            "ms" => 1e6,
            "s" => 1e9,
            "m" => 60e9,
            "h" => 3600e9,
            _ => return Err(invalid()),
        };
        total += number * nanos;
        rest = &rest[unit_len..];
    }
    Ok(Duration::from_nanos(total as u64))
}

pub fn run(args: &[String], env: &mut Env, stdout: &mut dyn Write, stderr: &mut dyn Write) -> i32 {
    let argv = std::iter::once("folio-verify".to_string()).chain(args.iter().cloned());
    let cli = match Cli::try_parse_from(argv) {
        Ok(cli) => cli,
        Err(err)
            if matches!(
                err.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ) =>
        {
            let _ = write!(stdout, "{}", err.render());
            return 0;
        }
        Err(err) => {
            let text = err.render().to_string();
            let text = text.strip_prefix("error: ").unwrap_or(&text);
            let _ = writeln!(stderr, "folio-verify: {}", text.trim_end());
            return 2;
        }
    };
    let result = match cli.command {
        Some(Commands::Plugin {
            action: PluginAction::Install,
        }) => plugin_install(env, stdout).map(|()| false),
        Some(Commands::Hook {
            hook: HookKind::PreToolUse,
        }) => hook(env, stdout).map(|()| false),
        Some(Commands::Runs(args)) => list_runs(&args, env, stdout).map(|()| false),
        Some(Commands::Show(args)) => show_run(&args, env, stdout).map(|()| false),
        Some(Commands::Send(args)) => send_run(args, env, stdout).map(|()| false),
        None => verify(cli.verify, env, stdout),
    };
    match result {
        Ok(false) => 0,
        Ok(true) => 1,
        Err(message) => {
            let _ = writeln!(stderr, "folio-verify: {message}");
            2
        }
    }
}

fn saved_runs(env: &Env, repo: &Path) -> Result<(Runs, PathBuf), String> {
    let folder = env.runs_dir.clone().ok_or(NO_DATA_DIR)?;
    let dir = repo
        .canonicalize()
        .map_err(|err| format!("{}: {err}", repo.display()))?;
    Ok((Runs::new(folder), dir))
}

fn wants_text(format: Option<&str>, env: &Env) -> bool {
    format.map_or(env.tty, |format| format == "text")
}

fn named_files(files: &[String]) -> String {
    let shown = files[..files.len().min(MAX_NAMED_FILES)].join(", ");
    match files.len().saturating_sub(MAX_NAMED_FILES) {
        0 => shown,
        more => format!("{shown} and {more} more"),
    }
}

fn state_of(run: &SavedRun) -> Since {
    let now = identity::files(&run.dir).map_err(|err| err.to_string());
    let programs: Vec<String> = run.tools.keys().cloned().collect();
    run.since(&now, &identity::tools(&run.dir, &programs))
}

fn state_lines(since: &Since) -> String {
    let mut lines = match since.current {
        Some(true) => "current: the files and tools are the same as in this run\n".to_string(),
        Some(false) => "not current: this run does not describe the files or tools of now\n".into(),
        None => "it is not known if this run is current\n".to_string(),
    };
    for (what, value) in [
        ("changed files", named_files(&since.files)),
        ("changed tools", since.tools.join(", ")),
        ("reason", since.reason.clone()),
    ] {
        if !value.is_empty() {
            let _ = writeln!(lines, "{what}: {value}");
        }
    }
    lines
}

fn list_runs(args: &RunsArgs, env: &Env, stdout: &mut dyn Write) -> Result<(), String> {
    let (runs, dir) = saved_runs(env, &args.repo)?;
    let mut found = runs.list(&dir).map_err(|err| err.to_string())?;
    let total = found.len();
    found.truncate(args.limit);
    let now = identity::files(&dir).map_err(|err| err.to_string());
    let programs: Vec<String> = found
        .iter()
        .flat_map(|run| run.tools.keys().cloned())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let tools = identity::tools(&dir, &programs);
    let current = |run: &SavedRun| run.is_current(&now, &tools);
    let mut out = String::new();
    if wants_text(args.format.as_deref(), env) {
        for run in &found {
            let _ = writeln!(
                out,
                "{}  {}  {:<11}  {:<11}  {}",
                run.run_id,
                run.started_at.format("%Y-%m-%d %H:%M:%S"),
                run.report.outcome,
                match current(run) {
                    Some(true) => "current",
                    Some(false) => "not current",
                    None => "not known",
                },
                run.report.goal
            );
        }
        if total > found.len() {
            let _ = writeln!(out, "{} more runs", total - found.len());
        }
    } else {
        let listed: Vec<_> = found
            .iter()
            .map(|run| {
                serde_json::json!({
                    "run_id": run.run_id,
                    "started_at": run.started_at,
                    "outcome": run.report.outcome,
                    "current": current(run),
                    "goal": run.report.goal,
                })
            })
            .collect();
        let _ = writeln!(
            out,
            "{}",
            serde_json::json!({"runs": listed, "total": total})
        );
    }
    stdout
        .write_all(out.as_bytes())
        .map_err(|err| err.to_string())
}

fn show_run(args: &ShowArgs, env: &Env, stdout: &mut dyn Write) -> Result<(), String> {
    let (runs, dir) = saved_runs(env, &args.repo)?;
    let run = runs.find(&dir, &args.run).map_err(|err| err.to_string())?;
    let text = wants_text(args.format.as_deref(), env);
    let mut out = String::new();
    if let Some(id) = &args.diagnostic {
        let failures = run.failures(id);
        if failures.is_empty() {
            return Err(format!("run {} has no diagnostic {id:?}", run.run_id));
        }
        if text {
            for failure in failures {
                let _ = writeln!(
                    out,
                    "{} ({})\n{}",
                    label(failure.package, failure.check),
                    failure.command,
                    described(failure.diagnostic)
                );
            }
        } else {
            let shown = serde_json::json!({
                "run_id": run.run_id,
                "current": state_of(&run).current,
                "failures": failures,
            });
            let _ = writeln!(out, "{shown}");
        }
    } else if text {
        let _ = writeln!(
            out,
            "run {}, {}, {}",
            run.run_id,
            run.started_at.format("%Y-%m-%d %H:%M:%S UTC"),
            run.report.outcome
        );
        let _ = writeln!(out, "{}", state_lines(&state_of(&run)));
        out.push_str(&run.report.text());
    } else {
        let mut shown = run.report.compact_with_diagnostics();
        shown["started_at"] = serde_json::json!(run.started_at);
        shown["finished_at"] = serde_json::json!(run.finished_at);
        shown["goal"] = run.report.goal.as_str().into();
        let since = state_of(&run);
        shown["current"] = serde_json::json!(since.current);
        if !since.files.is_empty() {
            let named = &since.files[..since.files.len().min(MAX_NAMED_FILES)];
            shown["changed_files"] = serde_json::json!(named);
            shown["changed_files_total"] = since.files.len().into();
        }
        if !since.tools.is_empty() {
            shown["changed_tools"] = serde_json::json!(since.tools);
        }
        if !since.reason.is_empty() {
            shown["current_reason"] = since.reason.into();
        }
        let _ = writeln!(out, "{shown}");
    }
    stdout
        .write_all(out.as_bytes())
        .map_err(|err| err.to_string())
}

fn send_run(args: SendArgs, env: &Env, stdout: &mut dyn Write) -> Result<(), String> {
    let (runs, dir) = saved_runs(env, &args.repo)?;
    let run = runs.find(&dir, &args.run).map_err(|err| err.to_string())?;
    let mut target = run.target.clone();
    if !args.ticket.is_empty() || !args.plan.is_empty() {
        target.ticket = args.ticket;
        target.plan = args.plan;
    }
    if !args.folio_project.is_empty() {
        target.project = args.folio_project;
    }
    if !target.is_set() {
        return Err(format!(
            "run {} was not for a ticket or plan. Give --ticket or --plan",
            run.run_id
        ));
    }
    let call = |argv: &[String], stdin: &str| (env.folio)(argv, stdin);
    let mut out = String::new();
    if let Some(log) = folio::logged_before(&target, &run.run_id, &call)? {
        let _ = writeln!(
            out,
            "The {} already has run {} as work log {log}. Nothing was sent.",
            target.name(),
            run.run_id
        );
    } else {
        let evidence = Evidence {
            ran_at: Some(run.finished_at),
            ..Evidence::of(&run.report, &run.run_id)
        };
        let body = format!(
            "{}\nThis run ended at {}. It was sent to folio later.\n",
            folio::body(&run.report),
            run.finished_at.format("%Y-%m-%d %H:%M:%S UTC")
        );
        let logged = folio::log(&target, &evidence, &body, &call);
        if logged.id.is_empty() {
            return Err(logged.note);
        }
        let _ = writeln!(out, "{}", logged.note);
        if run.report.failed() {
            out.push_str(
                "The complete output of failed checks is not saved, so it was not sent.\n",
            );
        }
    }
    stdout
        .write_all(out.as_bytes())
        .map_err(|err| err.to_string())
}

fn hook(env: &mut Env, stdout: &mut dyn Write) -> Result<(), String> {
    if env.inner {
        return Ok(());
    }
    #[derive(Deserialize, Default)]
    #[serde(default)]
    struct Input {
        command: String,
    }
    #[derive(Deserialize)]
    struct Event {
        #[serde(default)]
        tool_name: String,
        #[serde(default)]
        tool_input: Input,
    }
    let mut raw = Vec::new();
    if env.stdin.read_to_end(&mut raw).is_err() {
        return Ok(());
    }
    let Ok(event) = serde_json::from_slice::<Event>(&raw) else {
        return Ok(());
    };
    if event.tool_name != "Bash" {
        return Ok(());
    }
    let Some(reason) = guard::check(&event.tool_input.command) else {
        return Ok(());
    };
    let decision = serde_json::json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": reason,
        }
    });
    writeln!(stdout, "{decision}").map_err(|err| err.to_string())
}

fn plugin_install(env: &Env, stdout: &mut dyn Write) -> Result<(), String> {
    let dest = env
        .plugin_dir
        .clone()
        .ok_or("cannot find the user config directory")?;
    setup::write(FILES, &dest).map_err(|err| err.to_string())?;
    let say = |stdout: &mut dyn Write, line: String| {
        writeln!(stdout, "{line}").map_err(|err| err.to_string())
    };
    say(
        stdout,
        format!("Wrote the folio-verify plugin to {}.", dest.display()),
    )?;
    let path = env
        .settings
        .clone()
        .ok_or("cannot find the home directory")?;
    let dir = dest.display().to_string();
    let changed = setup::register(&path, &dir).map_err(|err| err.to_string())?;
    if changed {
        say(
            stdout,
            format!(
                "Added it to CLAUDE_CODE_PLUGIN_DIRS in {}. New Claude Code sessions load it.",
                path.display()
            ),
        )
    } else {
        say(
            stdout,
            format!(
                "CLAUDE_CODE_PLUGIN_DIRS in {} already names it.",
                path.display()
            ),
        )
    }
}

struct Unit {
    pkg: String,
    dir: PathBuf,
    steps: Vec<Step>,
    required: Option<Vec<Kind>>,
    page: Mutex<Option<(PathBuf, String)>>,
}

impl Unit {
    fn new(pkg: String, dir: PathBuf, steps: Vec<Step>, required: Option<Vec<Kind>>) -> Unit {
        Unit {
            pkg,
            dir,
            steps,
            required,
            page: Mutex::new(None),
        }
    }
}

fn named(pkg: &str, err: impl std::fmt::Display) -> String {
    if pkg.is_empty() {
        err.to_string()
    } else {
        format!("{pkg}: {err}")
    }
}

fn within(pkg: &str, files: &[String]) -> Vec<String> {
    if pkg.is_empty() {
        return files.to_vec();
    }
    let prefix = format!("{pkg}/");
    files
        .iter()
        .filter_map(|file| file.strip_prefix(&prefix).map(String::from))
        .collect()
}

fn packages(
    dir: &Path,
    changed: &[String],
    mode: Mode,
) -> Result<(Vec<Pick>, Vec<String>), String> {
    let ws = Workspace::load(dir).map_err(|err| format!("workspace: {err}"))?;
    let members = ws.dirs();
    if members.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let picks = match mode {
        Mode::All => ws.all("--all"),
        _ => ws.select(changed),
    };
    let excluded = members
        .into_iter()
        .filter(|member| picks.iter().all(|pick| pick.package != *member))
        .collect();
    Ok((picks, excluded))
}

fn units(
    dir: &Path,
    changed: &[String],
    picks: &[Pick],
    options: &Options,
) -> Result<Vec<Unit>, String> {
    let present: Vec<String> = changed
        .iter()
        .filter(|file| dir.join(file).exists())
        .cloned()
        .collect();
    let shared = profile::load(dir).map_err(|err| err.to_string())?.required;
    std::iter::once(String::new())
        .chain(picks.iter().map(|pick| pick.package.clone()))
        .map(|pkg| {
            let unit_dir = dir.join(&pkg);
            let profile = profile::load(&unit_dir).map_err(|err| named(&pkg, err))?;
            let options = Options {
                changed: within(&pkg, &present),
                ..options.clone()
            };
            let steps = plan::build(&profile, &options);
            let required = profile.required.or_else(|| shared.clone());
            Ok(Unit::new(pkg, unit_dir, steps, required))
        })
        .collect()
}

fn test_unit(dir: &Path, file: &str) -> Result<Unit, String> {
    let absolute = std::path::absolute(file).map_err(|err| err.to_string())?;
    let rel = absolute
        .strip_prefix(dir)
        .map_err(|_| format!("--test: {file} is outside the repo"))?;
    let meta = std::fs::metadata(&absolute).map_err(|_| format!("--test: no such file: {file}"))?;
    if meta.is_dir() {
        return Err(format!("--test: {file} is a directory. Give one test file"));
    }
    let rel = rel.to_string_lossy().replace('\\', "/");
    let ws = Workspace::load(dir).map_err(|err| format!("workspace: {err}"))?;
    let pkg = if ws.dirs().is_empty() {
        String::new()
    } else {
        ws.owner(&rel).unwrap_or_default()
    };
    let unit_dir = dir.join(&pkg);
    let profile = profile::load(&unit_dir).map_err(|err| named(&pkg, err))?;
    let inside = within(&pkg, std::slice::from_ref(&rel))
        .into_iter()
        .next()
        .unwrap_or(rel);
    let step = plan::test_file(&profile, &unit_dir, &inside).map_err(|err| named(&pkg, err))?;
    let required = match profile.required {
        Some(required) => Some(required),
        None => profile::load(dir).map_err(|err| err.to_string())?.required,
    };
    Ok(Unit::new(pkg, unit_dir, vec![step], required))
}

const CLEAN_NOTE: &str = "No file differs from HEAD, so only the root checks ran. Use --base <ref> to cover committed changes, or --all for every package.";

struct Packaged<'a> {
    session: &'a Session,
    pkg: &'a str,
}

impl Observer for Packaged<'_> {
    fn check_started(&self, check: &Check) {
        self.session.check_started(&Check {
            package: self.pkg.to_string(),
            ..check.clone()
        });
    }

    fn check_finished(&self, check: &Check) {
        self.session.check_finished(&Check {
            package: self.pkg.to_string(),
            ..check.clone()
        });
    }
}

fn connect(off: bool, socket: &Result<PathBuf, String>) -> (Session, Desktop) {
    let desktop = |reason: String| Desktop {
        connected: false,
        run_id: String::new(),
        reason,
    };
    if off {
        return (Session::off(), desktop("--no-desktop".into()));
    }
    let path = match socket {
        Ok(path) => path,
        Err(err) => return (Session::off(), desktop(err.clone())),
    };
    let session = Session::dial(path);
    if session.connected() {
        (session, desktop(String::new()))
    } else {
        let reason = format!("no desktop listening at {}", path.display());
        (session, desktop(reason))
    }
}

fn stacks(dir: &Path) -> Vec<String> {
    detect::stacks(dir)
        .into_iter()
        .filter_map(|stack| {
            serde_json::to_value(stack)
                .ok()
                .and_then(|value| value.as_str().map(String::from))
        })
        .collect()
}

fn label(pkg: &str, name: &str) -> String {
    if pkg.is_empty() {
        name.to_string()
    } else {
        format!("{pkg} {name}")
    }
}

fn excerpts(backend: &dyn Backend, checks: &[Check]) -> (Vec<Judgment>, Vec<String>) {
    let results: Vec<Result<Judgment, String>> = thread::scope(|scope| {
        let handles: Vec<_> = checks
            .iter()
            .filter(|c| c.status == Status::Fail)
            .map(|c| {
                scope.spawn(move || {
                    let request = ExcerptRequest {
                        check: c.name.clone(),
                        command: c.command.clone(),
                        output: c.output.clone(),
                    };
                    backend
                        .excerpt(&request)
                        .map(|excerpt| Judgment {
                            kind: "failure".into(),
                            check: c.name.clone(),
                            package: c.package.clone(),
                            verdict: excerpt.summary,
                            lines: excerpt.lines,
                            ..Judgment::default()
                        })
                        .map_err(|err| {
                            format!(
                                "The failure excerpt for {} is not available: {err}",
                                label(&c.package, &c.name)
                            )
                        })
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().expect("an excerpt thread panicked"))
            .collect()
    });
    let mut judgments = Vec::new();
    let mut notes = Vec::new();
    for result in results {
        match result {
            Ok(judgment) => judgments.push(judgment),
            Err(note) => notes.push(note),
        }
    }
    (judgments, notes)
}

fn judge_page(
    unit: &Unit,
    backend: &dyn Backend,
    goal: &str,
    checks: &[&Check],
) -> (Option<Judgment>, Option<String>) {
    let Some((screenshot, url)) = unit.page.lock().unwrap().clone() else {
        return (None, None);
    };
    if goal.is_empty() {
        return (None, None);
    }
    let unsettled = checks.iter().any(|c| {
        c.name == Kind::Ui.as_str() && c.status != Status::Pass && c.status != Status::Fail
    });
    if unsettled || !screenshot.exists() {
        return (None, None);
    }
    let request = JudgeRequest {
        goal: goal.to_string(),
        url,
        screenshot: screenshot.clone(),
    };
    match backend.judge(&request) {
        Ok(verdict) => (
            Some(Judgment {
                kind: "ui".into(),
                check: Kind::Ui.to_string(),
                verdict,
                evidence: screenshot.display().to_string(),
                ..Judgment::default()
            }),
            None,
        ),
        Err(err) => (
            None,
            Some(format!("The UI judgment is not available: {err}")),
        ),
    }
}

fn gap_note(missing: &[(String, String)], packaged: bool) -> String {
    let verb = if missing.len() == 1 {
        "check is"
    } else {
        "checks are"
    };
    let mut by_check: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (check, pkg) in missing {
        let pkg = if pkg.is_empty() { "." } else { pkg.as_str() };
        by_check.entry(check).or_default().push(pkg);
    }
    let parts: Vec<String> = by_check
        .into_iter()
        .map(|(name, pkgs)| {
            if packaged {
                format!("{name} ({})", pkgs.join(", "))
            } else {
                name.to_string()
            }
        })
        .collect();
    format!(
        "{} {verb} not configured: {}. Run folio-verify with --propose to get proposed commands.",
        missing.len(),
        parts.join(", ")
    )
}

fn proposals(
    backend: &dyn Backend,
    dir: &Path,
    wanted: Vec<String>,
    stacks: Vec<String>,
    write: bool,
) -> (Vec<Judgment>, Vec<String>) {
    let request = ProposeRequest {
        checks: wanted.clone(),
        stacks,
    };
    let raw = match backend.propose(&request) {
        Ok(raw) => raw,
        Err(err) => {
            return (
                Vec::new(),
                vec![format!("Proposals are not available: {err}")],
            );
        }
    };
    let (kept, mut notes) = propose::ground(dir, &wanted, raw);
    let judgments: Vec<Judgment> = kept.iter().map(propose::judgment).collect();
    if !write || kept.is_empty() {
        return (judgments, notes);
    }
    match propose::write(dir, &kept) {
        Err(err) => notes.push(err.to_string()),
        Ok((written, skipped)) => {
            notes.extend(skipped);
            match written.len() {
                0 => {}
                1 => notes.push(format!(
                    "Wrote the proposal for {} to {OVERRIDE_FILE}. Run folio-verify again to run it.",
                    written[0]
                )),
                _ => notes.push(format!(
                    "Wrote the proposals for {} to {OVERRIDE_FILE}. Run folio-verify again to run them.",
                    written.join(", ")
                )),
            }
        }
    }
    (judgments, notes)
}

fn verify(args: VerifyArgs, env: &mut Env, stdout: &mut dyn Write) -> Result<bool, String> {
    let env: &Env = env;
    let started_at = chrono::Utc::now();
    let format = args
        .format
        .clone()
        .unwrap_or_else(|| if env.tty { "text" } else { "json" }.into());
    let target = Target {
        ticket: args.ticket.clone(),
        plan: args.plan.clone(),
        project: args.folio_project.clone(),
    };
    if !target.ticket.is_empty() && !target.plan.is_empty() {
        return Err("--ticket and --plan: give one of them, not both".into());
    }
    if !target.project.is_empty() && !target.is_set() {
        return Err("--folio-project needs --ticket or --plan".into());
    }
    let propose_on = args.propose || args.write_proposals;
    if propose_on && args.no_model {
        return Err(
            "--propose and --write-proposals need the model, so they do not work with --no-model"
                .into(),
        );
    }
    if args.no_model && (args.interpret || args.judge_ui) {
        return Err("--interpret and --judge-ui do not work with --no-model".into());
    }
    if format != "json" && format != "text" {
        return Err("--format must be json or text".into());
    }
    if !args.test_file.is_empty() {
        if !args.scope.is_empty() {
            return Err("--test runs only the test check. Do not use it with --scope".into());
        }
        if !args.skip.is_empty() {
            return Err(
                "--test and --skip: --test runs only the test check, so do not give --skip".into(),
            );
        }
        if args.changed_only {
            return Err("--test and --changed-only: give one of them, not both".into());
        }
        if args.base.is_some() {
            return Err("--test and --base: give one of them, not both".into());
        }
        if args.all {
            return Err("--test and --all: give one of them, not both".into());
        }
    }
    if args.all && args.base.is_some() {
        return Err("--base and --all: give one of them, not both".into());
    }
    if args.all && args.changed_only {
        return Err("--all and --changed-only: give one of them, not both".into());
    }
    let scoped = plan::parse_checks(&args.scope).map_err(|err| err.to_string())?;
    let skipped = plan::parse_checks(&args.skip).map_err(|err| err.to_string())?;
    let dir = std::path::absolute(&args.repo).map_err(|err| err.to_string())?;
    if !dir.is_dir() {
        return Err(format!("no such directory: {}", dir.display()));
    }

    let mut report = Report {
        repo: detect::repo_key(&dir),
        path: detect::repo_path(&dir),
        goal: args.goal.clone(),
        stacks: stacks(&dir),
        ..Report::default()
    };
    let mut selection = Selection {
        head_commit: detect::head(&dir).unwrap_or_default(),
        ..Selection::default()
    };
    if args.all {
        selection.mode = Mode::All;
    }
    let found = match &args.base {
        Some(base) => {
            selection.mode = Mode::Base;
            selection.base = base.clone();
            selection.base_commit =
                detect::merge_base(&dir, base).map_err(|err| format!("--base: {err}"))?;
            Ok(detect::changed_since(&dir, &selection.base_commit)
                .map_err(|err| format!("--base: {err}"))?)
        }
        None => detect::changed_files(&dir),
    };
    let changed = match found {
        Ok(changed) => changed,
        Err(err) if args.changed_only => {
            return Err(format!("--changed-only needs a git repository: {err}"));
        }
        Err(err) => {
            report.notes.push(err.to_string());
            selection.unknown_changes = !args.all;
            Vec::new()
        }
    };
    report.changed_files = changed.clone();

    let lints = args.test_file.is_empty()
        && (scoped.is_empty() || scoped.contains(&Kind::Lint))
        && !skipped.contains(&Kind::Lint);
    let all = if args.test_file.is_empty() {
        (selection.packages, selection.excluded) = packages(&dir, &changed, selection.mode)?;
        if changed.is_empty()
            && selection.mode == Mode::Worktree
            && !selection.unknown_changes
            && !selection.excluded.is_empty()
        {
            report.notes.push(CLEAN_NOTE.into());
        }
        let picks = selection.packages.clone();
        report.selection = Some(selection);
        units(
            &dir,
            &changed,
            &picks,
            &Options {
                scope: scoped,
                skip: skipped,
                changed_only: args.changed_only,
                changed: Vec::new(),
            },
        )?
    } else {
        vec![test_unit(&dir, &args.test_file)?]
    };
    let audit_base = report
        .selection
        .as_ref()
        .map(|selection| selection.base_commit.as_str())
        .filter(|commit| !commit.is_empty())
        .unwrap_or("HEAD")
        .to_string();

    let before = identity::files(&dir);
    let programs = identity::programs(all.iter().flat_map(|unit| {
        unit.steps
            .iter()
            .filter(|step| step.status == plan::Status::Pending)
            .map(|step| (unit.dir.as_path(), &step.argv[..]))
    }));
    let versions = {
        let dir = dir.clone();
        thread::spawn(move || identity::tools(&dir, &programs))
    };

    let initial: Vec<Check> = all
        .iter()
        .flat_map(|unit| {
            check::initial(&unit.steps).into_iter().map(|c| Check {
                package: unit.pkg.clone(),
                ..c
            })
        })
        .collect();
    let (session, mut desktop) = connect(args.no_desktop, &env.socket);
    session.start(&report, &initial);

    let cache_dir = env.cache_dir.as_ref();
    let new_browser = &env.browser;
    let timeout = args.timeout;
    for unit in &all {
        let observer = Packaged {
            session: &session,
            pkg: &unit.pkg,
        };
        let page_runner = |step: &Step, cancel: &Cancel| -> Check {
            let Some(cache) = cache_dir else {
                return Check {
                    name: step.check.to_string(),
                    status: Status::Skipped,
                    reason: "no cache folder for screenshots".into(),
                    ..Check::default()
                };
            };
            let screenshot =
                ui::screenshot_path(cache, &unit.dir.display().to_string(), chrono::Utc::now());
            *unit.page.lock().unwrap() = Some((screenshot.clone(), step.url.clone()));
            let browser = new_browser(&cache.join("folio-verify").join("node"));
            ui::run(
                &ui::Options {
                    repo: unit.dir.clone(),
                    dev_server: step.argv.clone(),
                    url: step.url.clone(),
                    screenshot,
                    timeout,
                    browser: browser.as_ref(),
                },
                cancel,
            )
        };
        let checks = check::run(
            &unit.dir,
            &unit.steps,
            args.timeout,
            &env.cancel,
            Some(&observer),
            Some(&page_runner),
        );
        report
            .measured
            .checks
            .extend(checks.into_iter().map(|c| Check {
                package: unit.pkg.clone(),
                ..c
            }));
    }
    if let (Ok(before), Ok(after)) = (&before, identity::files(&dir))
        && before.tree != after.tree
    {
        let files = identity::differences(&dir, before, &after).unwrap_or_default();
        report.notes.push(format!(
            "Files changed while the checks ran, so this run is not current: {}",
            named_files(&files)
        ));
    }
    let failed = report.failed();
    let required = all
        .iter()
        .filter_map(|unit| Some((unit.pkg.clone(), unit.required.clone()?)))
        .collect();
    report.settle(&required, env.cancel.is_cancelled());
    if lints && fallow::applies(&dir, &changed) {
        match fallow::audit(&dir, &audit_base) {
            Ok(commentary) => report.commentary = Some(commentary),
            Err(err) => report
                .notes
                .push(format!("The fallow commentary is not available: {err}")),
        }
    }
    let judged = |report: &mut Report, judgments: Vec<Judgment>, notes: Vec<String>| {
        for judgment in &judgments {
            session.judged(judgment);
        }
        report.judgment.extend(judgments);
        report.notes.extend(notes);
    };
    if failed && args.interpret {
        let backend = (env.backend)(&dir);
        let (judgments, notes) = excerpts(backend.as_ref(), &report.measured.checks);
        judged(&mut report, judgments, notes);
    }
    if args.judge_ui {
        for unit in &all {
            let own: Vec<&Check> = report
                .measured
                .checks
                .iter()
                .filter(|c| c.package == unit.pkg)
                .collect();
            let backend = (env.backend)(&unit.dir);
            let (judgment, note) = judge_page(unit, backend.as_ref(), &args.goal, &own);
            if let Some(judgment) = judgment {
                let judgment = Judgment {
                    package: unit.pkg.clone(),
                    ..judgment
                };
                judged(&mut report, vec![judgment], Vec::new());
            }
            report.notes.extend(note);
        }
    }
    let missing: Vec<(String, String)> = report
        .measured
        .checks
        .iter()
        .filter(|c| c.status == Status::NotConfigured && c.name != Kind::Ui.as_str())
        .map(|c| (c.name.clone(), c.package.clone()))
        .collect();
    if !missing.is_empty() {
        if propose_on {
            for unit in &all {
                let wanted: Vec<String> = missing
                    .iter()
                    .filter(|(_, pkg)| *pkg == unit.pkg)
                    .map(|(check, _)| check.clone())
                    .collect();
                if wanted.is_empty() {
                    continue;
                }
                let backend = (env.backend)(&unit.dir);
                let (judgments, notes) = proposals(
                    backend.as_ref(),
                    &unit.dir,
                    wanted,
                    stacks(&unit.dir),
                    args.write_proposals,
                );
                let judgments = judgments
                    .into_iter()
                    .map(|j| Judgment {
                        package: unit.pkg.clone(),
                        ..j
                    })
                    .collect();
                let notes = notes
                    .into_iter()
                    .map(|note| named(&unit.pkg, note))
                    .collect();
                judged(&mut report, judgments, notes);
            }
        } else {
            report.notes.push(gap_note(&missing, all.len() > 1));
        }
    }
    session.finish(report.outcome);
    if desktop.reason.is_empty() && !session.connected() {
        desktop.reason = "the desktop stopped receiving during the run".into();
    }
    desktop.connected = session.connected();
    if desktop.connected {
        desktop.run_id = session.run_id().to_string();
    }
    report.desktop = Some(desktop);
    report.run_id = session.run_id().to_string();
    let mut lost = false;
    if target.is_set() {
        let body = folio::body(&report);
        let evidence = Evidence::of(&report, session.run_id());
        let call = |argv: &[String], stdin: &str| (env.folio)(argv, stdin);
        let logged = folio::log(&target, &evidence, &body, &call);
        lost = logged.id.is_empty();
        report.notes.push(logged.note);
        report.notes.extend(folio::keep_outputs(
            &target,
            &logged.id,
            &report.measured.checks,
            &call,
        ));
    }

    let saved = env
        .runs_dir
        .as_ref()
        .ok_or_else(|| NO_DATA_DIR.to_string())
        .and_then(|folder| {
            let run = SavedRun {
                version: runs::VERSION,
                run_id: report.run_id.clone(),
                started_at,
                finished_at: chrono::Utc::now(),
                dir: dir.canonicalize().map_err(|err| err.to_string())?,
                target: target.clone(),
                files: before.ok(),
                tools: versions.join().unwrap_or_default(),
                details: runs::details(&report.measured.checks),
                report: report.clone(),
            };
            Runs::new(folder).save(&run).map_err(|err| err.to_string())
        });
    match saved {
        Err(reason) => report
            .notes
            .push(format!("This run was not saved: {reason}")),
        Ok(()) if lost => report.notes.push(format!(
            "Send it later with folio-verify send {}",
            report.run_id
        )),
        Ok(()) => {}
    }

    let out = if format == "text" {
        report.text()
    } else if args.full {
        format!("{}\n", report.json())
    } else {
        format!("{}\n", report.compact())
    };
    stdout
        .write_all(out.as_bytes())
        .map_err(|err| err.to_string())?;
    Ok(failed || report.outcome == Outcome::Cancelled)
}
