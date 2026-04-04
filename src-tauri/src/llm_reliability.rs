//! Small in-process circuit breaker for LiteLLM calls (Milestone 16).
//! Opens after `FAILURES_TO_OPEN` consecutive failures; stays open for `OPEN_SECS`, then half-open (one try).

use std::sync::Mutex;
use std::time::{Duration, Instant};

const FAILURES_TO_OPEN: u32 = 5;
const OPEN_SECS: u64 = 60;

struct Inner {
    consecutive_failures: u32,
    open_until: Option<Instant>,
}

static LLM_CIRCUIT: Mutex<Inner> = Mutex::new(Inner {
    consecutive_failures: 0,
    open_until: None,
});

/// Returns `Err(())` if the circuit is open (callers map to user-facing error).
pub fn llm_circuit_check() -> Result<(), ()> {
    let mut g = LLM_CIRCUIT.lock().map_err(|_| ())?;
    let now = Instant::now();
    if let Some(until) = g.open_until {
        if now < until {
            return Err(());
        }
        // Half-open: allow a single probe; clear gate (failures still counted on next failure).
        g.open_until = None;
    }
    Ok(())
}

pub fn llm_circuit_on_success() {
    if let Ok(mut g) = LLM_CIRCUIT.lock() {
        g.consecutive_failures = 0;
        g.open_until = None;
    }
}

pub fn llm_circuit_on_failure() {
    if let Ok(mut g) = LLM_CIRCUIT.lock() {
        g.consecutive_failures = g.consecutive_failures.saturating_add(1);
        if g.consecutive_failures >= FAILURES_TO_OPEN {
            g.open_until = Some(Instant::now() + Duration::from_secs(OPEN_SECS));
        }
    }
}
