//! Development browser reload notification entry point.

use std::sync::atomic::{AtomicU64, Ordering};

static RELOAD_VERSION: AtomicU64 = AtomicU64::new(0);

pub fn reload_clients() {
    RELOAD_VERSION.fetch_add(1, Ordering::Release);
}

pub fn version() -> u64 {
    RELOAD_VERSION.load(Ordering::Acquire)
}
