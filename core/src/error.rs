//! One error type for the whole core. It maps directly to the tool error shape
//! `{ "ok": false, "error": { "code", "message", "hint" } }`.

use std::fmt;

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct CoreError {
    pub code: &'static str,
    pub message: String,
    pub hint: String,
    /// Extra structured data, e.g. the validation report that caused the refusal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

pub type Result<T> = std::result::Result<T, CoreError>;

impl CoreError {
    pub fn new(code: &'static str, message: impl Into<String>, hint: impl Into<String>) -> Self {
        CoreError {
            code,
            message: message.into(),
            hint: hint.into(),
            details: None,
        }
    }
    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }
    pub fn not_found(what: impl Into<String>, hint: impl Into<String>) -> Self {
        Self::new("NOT_FOUND", what, hint)
    }
    pub fn invalid_input(message: impl Into<String>) -> Self {
        Self::new(
            "INVALID_INPUT",
            message,
            "Check the arguments against the tool description.",
        )
    }
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)?;
        if !self.hint.is_empty() {
            write!(f, " (hint: {})", self.hint)?;
        }
        Ok(())
    }
}

impl std::error::Error for CoreError {}

impl From<std::io::Error> for CoreError {
    fn from(e: std::io::Error) -> Self {
        let code = match e.kind() {
            std::io::ErrorKind::NotFound => "FILE_NOT_FOUND",
            std::io::ErrorKind::PermissionDenied => "PERMISSION_DENIED",
            _ => "IO_ERROR",
        };
        CoreError::new(
            code,
            e.to_string(),
            "Check the path exists and is readable and writable.",
        )
    }
}

impl From<rusqlite::Error> for CoreError {
    fn from(e: rusqlite::Error) -> Self {
        CoreError::new("DB_ERROR", e.to_string(), "If this persists, delete the database file; it can be rebuilt from the memory files (history will be lost).")
    }
}

impl From<serde_json::Error> for CoreError {
    fn from(e: serde_json::Error) -> Self {
        CoreError::new("JSON_ERROR", e.to_string(), "Pass well-formed JSON.")
    }
}
