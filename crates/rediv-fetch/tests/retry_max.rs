//! Retry delays at the far end of the attempt counter.

use std::time::Duration;

use rediv_fetch::RetryPolicy;

#[test]
fn the_last_possible_attempt_waits_the_maximum_delay() {
    let policy = RetryPolicy::default();
    assert_eq!(policy.delay_for_attempt(u32::MAX), Duration::from_secs(5));
}
