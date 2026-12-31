use thiserror::Error;

pub type DomainResult<T> = Result<T, DomainError>;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("{field} is required")]
    Required { field: &'static str },
    #[error("{field} must be at most {max} characters")]
    TooLong { field: &'static str, max: usize },
    #[error("{field} is invalid: {reason}")]
    Invalid { field: &'static str, reason: String },
    #[error("not found: {0}")]
    NotFound(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("conflict: {reason}")]
    Unverified { ticket: String, reason: String },
    #[error("uncommitted changes: {paths}")]
    UncommittedChanges { paths: String },
    #[error("conflict: several projects have the {record}")]
    SeveralProjects { record: String },
    #[error("conflict: {reference} names more than one record")]
    SeveralRecords { reference: String },
    #[error("relation is invalid: a decision replaces another only when it supersedes it")]
    DecisionNotSuperseded,
    #[error("invalid status transition from {from} to {to}")]
    InvalidTransition { from: String, to: String },
    #[error("storage error: {0}")]
    Storage(String),
    #[error("sync error: {0}")]
    Sync(String),
}
