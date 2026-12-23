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
            | DomainError::InvalidTransition { .. },
        ) => REJECTED,
        Some(DomainError::Storage(_) | DomainError::Sync(_)) | None => FAILURE,
    }
}
