//! How long a client over a rate limit waits, as it is told.

use std::time::Duration;

/// `wait` in whole seconds, for a `Retry-After` header and the message beside it: rounded up, as the framework's own
/// header, and at least one, so nobody is invited to a try that is still refused.
///
/// ```
/// use std::time::Duration;
///
/// use laravel_rust_support::seconds_to_wait;
///
/// assert_eq!(seconds_to_wait(Duration::from_millis(1_001)), 2);
/// assert_eq!(seconds_to_wait(Duration::ZERO), 1);
/// ```
#[must_use]
pub fn seconds_to_wait(wait: impl Into<Duration>) -> u64 {
    let wait = wait.into();
    let started_second = u64::from(wait.subsec_nanos() > 0);

    wait.as_secs().saturating_add(started_second).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wait_is_rounded_up_so_the_next_try_is_allowed() {
        for (wait, seconds) in [
            (Duration::ZERO, 1),
            (Duration::from_nanos(1), 1),
            (Duration::from_secs(1), 1),
            (Duration::new(1, 1), 2),
            (Duration::from_secs(60), 60),
            (Duration::MAX, u64::MAX),
        ] {
            assert_eq!(seconds_to_wait(wait), seconds, "{wait:?}");
        }
    }
}
