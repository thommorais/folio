use std::collections::BTreeMap;

use crate::{DomainError, DomainResult, VerifyRun};

pub const VERIFY_CHECKS: [&str; 5] = ["types", "lint", "test", "ui", "security"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckResult {
    Pass,
    Fail,
    Skipped,
    NotConfigured,
}

impl CheckResult {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "pass" => Some(CheckResult::Pass),
            "fail" => Some(CheckResult::Fail),
            "skipped" => Some(CheckResult::Skipped),
            "not_configured" => Some(CheckResult::NotConfigured),
            _ => None,
        }
    }
}

pub type CheckResults = BTreeMap<&'static str, CheckResult>;

pub fn parse_check_results(text: &str) -> DomainResult<CheckResults> {
    text.split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(|item| {
            item.split_once('=')
                .and_then(|(name, result)| {
                    let name = VERIFY_CHECKS.into_iter().find(|known| *known == name)?;
                    Some((name, CheckResult::parse(result)?))
                })
                .ok_or_else(|| DomainError::Invalid {
                    field: "checks",
                    reason: format!("{item:?} is not a check and its result"),
                })
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verification {
    Missing,
    Failed { run_id: String },
    Incomplete { unchecked: Vec<&'static str> },
    Passed,
}

pub fn verification(runs: impl IntoIterator<Item = VerifyRun>) -> Verification {
    let mut runs: Vec<VerifyRun> = runs.into_iter().collect();
    runs.sort_by_key(|run| run.at);
    let mut latest: BTreeMap<&'static str, (CheckResult, &str)> = BTreeMap::new();
    for run in &runs {
        for (check, result) in results_of(run) {
            latest.insert(check, (result, &run.id));
        }
    }
    if let Some((_, run_id)) = latest
        .values()
        .find(|(result, _)| *result == CheckResult::Fail)
    {
        return Verification::Failed {
            run_id: run_id.to_string(),
        };
    }
    if !latest
        .values()
        .any(|(result, _)| *result == CheckResult::Pass)
    {
        return Verification::Missing;
    }
    let unchecked: Vec<&'static str> = VERIFY_CHECKS
        .into_iter()
        .filter(|check| !latest.contains_key(check))
        .collect();
    if unchecked.is_empty() {
        Verification::Passed
    } else {
        Verification::Incomplete { unchecked }
    }
}

fn results_of(run: &VerifyRun) -> CheckResults {
    if let Some(checks) = &run.checks {
        return checks.clone();
    }
    let result = match (run.passed, run.failed) {
        (0, 0) => return CheckResults::new(),
        (_, 0) => CheckResult::Pass,
        _ => CheckResult::Fail,
    };
    VERIFY_CHECKS
        .into_iter()
        .map(|check| (check, result))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{CheckResult, parse_check_results};

    #[test]
    fn reads_check_results_and_refuses_unknown_ones() {
        let read = parse_check_results("types=pass, ui=not_configured").unwrap();
        assert_eq!(read["types"], CheckResult::Pass);
        assert_eq!(read["ui"], CheckResult::NotConfigured);

        for text in ["types", "types=great", "deploy=pass"] {
            assert!(parse_check_results(text).is_err(), "{text}");
        }
    }
}
