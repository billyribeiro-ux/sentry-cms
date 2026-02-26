// Grouping logic for events
// This module handles the calculation of grouping hashes for events

use serde_json::Value;
use sha2::{Digest, Sha256};

/// Configuration for event grouping
pub struct GroupingConfig {
    pub use_exception_type: bool,
    pub use_exception_value: bool,
    pub use_stacktrace: bool,
    pub use_transaction: bool,
    pub frame_depth: usize,
}

impl Default for GroupingConfig {
    fn default() -> Self {
        Self {
            use_exception_type: true,
            use_exception_value: true,
            use_stacktrace: true,
            use_transaction: true,
            frame_depth: 10,
        }
    }
}

/// Calculate a grouping hash for an event based on its content
pub fn calculate_grouping_hash(event: &Value, config: &GroupingConfig) -> String {
    let mut hasher = Sha256::new();

    if config.use_exception_type {
        if let Some(exception) = event.get("exception") {
            if let Some(values) = exception.get("values").and_then(|v| v.as_array()) {
                for exc in values {
                    if let Some(etype) = exc.get("type").and_then(|t| t.as_str()) {
                        hasher.update(etype.as_bytes());
                    }
                }
            }
        }
    }

    if config.use_stacktrace {
        if let Some(stacktrace) = event.get("stacktrace") {
            if let Some(frames) = stacktrace.get("frames").and_then(|f| f.as_array()) {
                for frame in frames.iter().rev().take(config.frame_depth) {
                    if let Some(filename) = frame.get("filename").and_then(|f| f.as_str()) {
                        hasher.update(filename.as_bytes());
                    }
                    if let Some(func) = frame.get("function").and_then(|f| f.as_str()) {
                        hasher.update(func.as_bytes());
                    }
                    if let Some(lineno) = frame.get("lineno").and_then(|l| l.as_i64()) {
                        hasher.update(&lineno.to_le_bytes());
                    }
                }
            }
        }
    }

    if config.use_transaction {
        if let Some(transaction) = event.get("transaction").and_then(|t| t.as_str()) {
            hasher.update(transaction.as_bytes());
        }
    }

    format!("{:x}", hasher.finalize())[..16].to_string()
}
