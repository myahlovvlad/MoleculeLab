//! Small, testable application core. Engine adapters do not own project state.
pub mod ai;
pub mod compute;
pub mod data;
pub mod domain;
pub mod molecule;
pub mod provenance;
pub mod scheduling;
pub mod workflow;
pub mod workspace;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidInput,
    Unsupported,
    BudgetExceeded,
    InvalidWorkflow,
    ApprovalRequired,
    ProviderError,
    StaleRevision,
    IntegrityError,
    StorageError,
    Busy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreError {
    pub code: ErrorCode,
    pub message: String,
}

impl CoreError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self { code, message: message.into() }
    }
}

impl std::fmt::Display for CoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}
impl std::error::Error for CoreError {}
pub type Result<T> = std::result::Result<T, CoreError>;
