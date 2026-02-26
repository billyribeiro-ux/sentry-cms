use serde_json::Value;
use sha2::{Digest, Sha256};

/// Calculate a grouping hash for an event based on its content
pub fn calculate_event_hash(event: &Value) -> String {
    let mut hasher = Sha256::new();

    // Include exception type and value in hash
    if let Some(exception) = event.get("exception") {
        if let Some(values) = exception.get("values").and_then(|v| v.as_array()) {
            for exc in values {
                if let Some(etype) = exc.get("type").and_then(|t| t.as_str()) {
                    hasher.update(etype.as_bytes());
                }
                if let Some(value) = exc.get("value").and_then(|v| v.as_str()) {
                    hasher.update(value.as_bytes());
                }
            }
        }
    }

    // Include stacktrace frames
    if let Some(stacktrace) = event.get("stacktrace") {
        if let Some(frames) = stacktrace.get("frames").and_then(|f| f.as_array()) {
            for frame in frames.iter().rev().take(10) {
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

    // Include transaction/culprit
    if let Some(transaction) = event.get("transaction").and_then(|t| t.as_str()) {
        hasher.update(transaction.as_bytes());
    }

    // Take first 16 characters of hex hash (64 bits of entropy)
    format!("{:x}", hasher.finalize())[..16].to_string()
}
