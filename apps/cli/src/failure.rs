use std::fmt;

use folio_domain::DomainError;

const FAILURE: i32 = 1;
const USAGE: i32 = 2;
const NOT_FOUND: i32 = 3;
const REJECTED: i32 = 4;

#[derive(Debug)]
pub enum Failure {
    Usage(String),
    NotFound(String),
    Rejected(String),
}

impl Failure {
    pub fn usage(message: impl Into<String>) -> Self {
        Self::Usage(message.into())
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound(message.into())
    }

    pub fn rejected(message: impl Into<String>) -> Self {
        Self::Rejected(message.into())
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) | Self::NotFound(message) | Self::Rejected(message) => {
                f.write_str(message)
            }
        }
    }
}

impl std::error::Error for Failure {}

pub fn message(error: &anyhow::Error) -> String {
    let hint = match error.downcast_ref::<DomainError>() {
        Some(DomainError::Unverified { ticket, .. }) => {
            format!("run folio-verify --ticket {ticket}, or pass --force <reason>")
        }
        Some(DomainError::UncommittedChanges { .. }) => {
            "commit, then run this again, or pass --allow-dirty".to_string()
        }
        Some(DomainError::SeveralProjects { .. }) => "pass --project".to_string(),
        Some(DomainError::SeveralRecords { .. }) => {
            "add --kind ticket, doc or knowledge".to_string()
        }
        Some(DomainError::DecisionNotSuperseded) => "use `folio decision supersede`".to_string(),
        _ => return error.to_string(),
    };
    format!("{error}; {hint}")
}

pub fn exit_code(error: &anyhow::Error) -> i32 {
    if let Some(failure) = error.downcast_ref::<Failure>() {
        return match failure {
            Failure::Usage(_) => USAGE,
            Failure::NotFound(_) => NOT_FOUND,
            Failure::Rejected(_) => REJECTED,
        };
    }
    match error.downcast_ref::<DomainError>() {
        Some(DomainError::NotFound(_)) => NOT_FOUND,
        Some(
            DomainError::Required { .. }
            | DomainError::TooLong { .. }
            | DomainError::Invalid { .. }
            | DomainError::Conflict(_)
            | DomainError::Unverified { .. }
            | DomainError::UncommittedChanges { .. }
            | DomainError::SeveralProjects { .. }
            | DomainError::SeveralRecords { .. }
            | DomainError::DecisionNotSuperseded
            | DomainError::InvalidTransition { .. },
        ) => REJECTED,
        Some(DomainError::Storage(_) | DomainError::Sync(_)) | None => FAILURE,
    }
}
