use std::path::Path;
use std::thread;
use std::time::Duration;

use verify_events::{Check, Status};

use crate::capture::{MAX_LOG, shorten};
use crate::diagnostics::{self, Extraction};
use crate::plan::{Status as Planned, Step};
use crate::profile::Check as Kind;
use crate::runner::{self, Cancel, Command, display};

pub const FILE_SCOPE: &str = "file";

pub trait Observer: Sync {
    fn check_started(&self, check: &Check);
    fn check_finished(&self, check: &Check);
}

pub type UiRunner<'a> = dyn Fn(&Step, &Cancel) -> Check + Sync + 'a;

pub fn run(
    dir: &Path,
    steps: &[Step],
    timeout: Duration,
    cancel: &Cancel,
    observe: Option<&dyn Observer>,
    ui: Option<&UiRunner>,
) -> Vec<Check> {
    let mut out: Vec<Option<Check>> = vec![None; steps.len()];
    let mut tests = Vec::new();
    let mut pages = Vec::new();
    thread::scope(|scope| {
        let mut together = Vec::new();
        for (i, step) in steps.iter().enumerate() {
            match (step.status, step.check) {
                (Planned::Pending, Kind::Test) => tests.push(i),
                (Planned::Pending, Kind::Ui) => pages.push(i),
                (Planned::Pending, _) => together.push((
                    i,
                    scope.spawn(move || measure(dir, step, timeout, cancel, observe)),
                )),
                _ => out[i] = Some(settled(step)),
            }
        }
        for (i, handle) in together {
            out[i] = Some(handle.join().expect("a check thread panicked"));
        }
    });
    for i in tests {
        out[i] = Some(measure(dir, &steps[i], timeout, cancel, observe));
    }
    for i in pages {
        out[i] = Some(page(&steps[i], cancel, observe, ui));
    }
    out.into_iter().map(Option::unwrap_or_default).collect()
}

pub fn initial(steps: &[Step]) -> Vec<Check> {
    steps
        .iter()
        .map(|step| match step.status {
            Planned::Pending => Check {
                name: step.check.to_string(),
                status: Status::Pending,
                command: display(&step.argv),
                source: step.source.clone(),
                ..Check::default()
            },
            _ => settled(step),
        })
        .collect()
}

fn settled(step: &Step) -> Check {
    Check {
        name: step.check.to_string(),
        status: if step.status == Planned::NotConfigured {
            Status::NotConfigured
        } else {
            Status::Skipped
        },
        source: step.source.clone(),
        reason: step.reason.clone(),
        ..Check::default()
    }
}

fn page(
    step: &Step,
    cancel: &Cancel,
    observe: Option<&dyn Observer>,
    ui: Option<&UiRunner>,
) -> Check {
    let Some(ui) = ui else {
        return Check {
            name: step.check.to_string(),
            status: Status::Skipped,
            source: step.source.clone(),
            reason: "the UI check is not available in this run".into(),
            ..Check::default()
        };
    };
    if let Some(observe) = observe {
        observe.check_started(&started(step, "all"));
    }
    let result = Check {
        source: step.source.clone(),
        scope: "all".into(),
        ..ui(step, cancel)
    };
    if let Some(observe) = observe {
        observe.check_finished(&result);
    }
    result
}

fn started(step: &Step, scope: &str) -> Check {
    Check {
        name: step.check.to_string(),
        command: display(&step.argv),
        source: step.source.clone(),
        scope: scope.into(),
        ..Check::default()
    }
}

fn measure(
    dir: &Path,
    step: &Step,
    timeout: Duration,
    cancel: &Cancel,
    observe: Option<&dyn Observer>,
) -> Check {
    let scope = if step.changed_only {
        "changed"
    } else if !step.file.is_empty() {
        FILE_SCOPE
    } else {
        "all"
    };
    if let Some(observe) = observe {
        observe.check_started(&started(step, scope));
    }
    let outcome = runner::run(
        &Command {
            argv: step.argv.clone(),
            dir: dir.to_path_buf(),
            timeout,
        },
        cancel,
    );
    let mut extraction = if outcome.exit_code == 0 {
        Extraction::default()
    } else {
        diagnostics::extract(&outcome.complete)
    };
    if outcome.exit_code != 0 && outcome.left_out > 0 {
        if !extraction.note.is_empty() {
            extraction.note.push_str(". ");
        }
        extraction.note.push_str(&format!(
            "the output was too long, so {} bytes in its middle were not read",
            outcome.left_out
        ));
    }
    let output = extraction
        .rest
        .as_ref()
        .map(|rest| runner::trim(rest, runner::MAX_LINES, runner::MAX_BYTES));
    let output_cut = output.is_some() || outcome.output != outcome.complete.trim_end_matches('\n');
    let result = Check {
        name: step.check.to_string(),
        status: if outcome.exit_code == 0 {
            Status::Pass
        } else {
            Status::Fail
        },
        command: outcome.command,
        source: step.source.clone(),
        exit_code: Some(outcome.exit_code),
        not_started: outcome.not_started,
        duration_ms: i64::try_from(outcome.duration.as_millis()).unwrap_or(i64::MAX),
        output_cut,
        output: output.unwrap_or(outcome.output),
        log: if outcome.exit_code == 0 {
            String::new()
        } else {
            shorten(outcome.complete, MAX_LOG)
        },
        diagnostics: extraction.diagnostics,
        details: extraction.details,
        diagnostics_note: extraction.note,
        scope: scope.into(),
        reason: step.reason.clone(),
        ..Check::default()
    };
    if let Some(observe) = observe {
        observe.check_finished(&result);
    }
    result
}
