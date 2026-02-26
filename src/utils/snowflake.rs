use std::sync::atomic::{AtomicU16, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const EPOCH: u64 = 1609459200000; // Jan 1, 2021 00:00:00 UTC
const REGION_ID_BITS: u8 = 6;
const WORKER_ID_BITS: u8 = 10;
const SEQUENCE_BITS: u8 = 12;

static SEQUENCE: AtomicU16 = AtomicU16::new(0);

/// Generate a snowflake ID
pub fn generate_snowflake_id() -> i64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;

    let timestamp = now.saturating_sub(EPOCH);
    let region_id = 0u64;
    let worker_id = 0u64;
    let sequence = SEQUENCE.fetch_add(1, Ordering::SeqCst) as u64 % 4096;

    let id = (timestamp << (REGION_ID_BITS + WORKER_ID_BITS + SEQUENCE_BITS))
        | (region_id << (WORKER_ID_BITS + SEQUENCE_BITS))
        | (worker_id << SEQUENCE_BITS)
        | sequence;

    id as i64
}
