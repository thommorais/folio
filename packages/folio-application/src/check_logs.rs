use std::sync::LazyLock;

use folio_domain::{DomainError, DomainResult, EntryKind};
use regex::{Captures, Regex};

use crate::Folio;

pub const MAX_LOG_BYTES: usize = 2 << 20;

const REDACTED: &str = "[redacted]";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeptLog {
    pub cut: bool,
    pub redacted: usize,
}

impl Folio {
    pub fn keep_check_log(
        &self,
        project_ref: &str,
        log_ref: &str,
        check: &str,
        output: &str,
    ) -> DomainResult<KeptLog> {
        let check = check.trim();
        if check.is_empty() {
            return Err(DomainError::Required { field: "check" });
        }
        let log = self.get_entry_of_kind(project_ref, EntryKind::Log, log_ref)?;
        let (clean, redacted) = redact(output);
        let (kept, cut) = cut(&clean);
        self.entries.put_check_log(&log, check, &kept)?;
        Ok(KeptLog { cut, redacted })
    }
}

static COLORS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\x1b\[[0-9;?]*[ -/]*[@-~]").expect("valid pattern"));

static SECRETS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        r"(?s)()-----BEGIN [A-Z ]*PRIVATE KEY-----.*?(?:-----END [A-Z ]*PRIVATE KEY-----|\z)",
        r"(?i)((?:set-)?cookie[\x22']?\s*:\s*[\x22']?)[^\r\n\x22']+",
        r"()\b(?:AKIA|ASIA)[0-9A-Z]{16}\b",
        r"()\bgh[pousr]_[0-9A-Za-z]{36,}",
        r"()\bgithub_pat_[0-9A-Za-z_]{22,}",
        r"()\bglpat-[0-9A-Za-z_-]{20,}",
        r"()\bxox[a-z]-[0-9A-Za-z-]{10,}",
        r"()\bsk-[0-9A-Za-z_-]{20,}",
        r"()\b[rs]k_(?:live|test)_[0-9A-Za-z]{16,}",
        r"()\bAIza[0-9A-Za-z_-]{35}",
        r"()\bnpm_[0-9A-Za-z]{36}",
        r"()\beyJ[0-9A-Za-z_-]{8,}\.eyJ[0-9A-Za-z_-]{8,}\.[0-9A-Za-z_-]*",
        r"(?i)(\b(?:bearer|basic)\s+)[0-9a-z._~+/=-]{16,}",
        r"(://[^\s/:@]*:)[^\s/@]+@",
        r"(?i)((?:secret|token|password|passwd|api[_-]?key|access[_-]?key|private[_-]?key|credentials?)[0-9a-z_.-]*[\x22']?\s*[=:]\s*[\x22']?)[^\s\x22',;&]{8,}",
    ]
    .iter()
    .map(|pattern| Regex::new(pattern).expect("valid pattern"))
    .collect()
});

pub fn redact(text: &str) -> (String, usize) {
    let mut clean = COLORS.replace_all(text, "").into_owned();
    let mut count = 0;
    for pattern in SECRETS.iter() {
        clean = pattern
            .replace_all(&clean, |found: &Captures| {
                let (whole, before) = (&found[0], &found[1]);
                if whole[before.len()..].starts_with(REDACTED) {
                    return whole.to_string();
                }
                count += 1;
                let after = if before.starts_with("://") { "@" } else { "" };
                format!("{before}{REDACTED}{after}")
            })
            .into_owned();
    }
    (clean, count)
}

pub fn cut(text: &str) -> (String, bool) {
    if text.len() <= MAX_LOG_BYTES {
        return (text.to_string(), false);
    }
    let half = MAX_LOG_BYTES / 2;
    let start = text.floor_char_boundary(half);
    let end = text.ceil_char_boundary(text.len() - half);
    let left_out = end - start;
    (
        format!(
            "{}\n… {left_out} bytes left out …\n{}",
            &text[..start],
            &text[end..]
        ),
        true,
    )
}
