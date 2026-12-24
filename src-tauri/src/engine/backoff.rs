//! Capped exponential backoff for automatic engine restarts.

use std::time::Duration;

/// Restart policy after crashes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackoffPolicy {
    /// Delay before the first restart.
    pub initial: Duration,
    /// Upper bound for any delay.
    pub max: Duration,
    /// Growth factor per consecutive failure.
    pub multiplier: u32,
    /// A run that stayed up at least this long resets the failure count.
    pub stable_after: Duration,
    /// Give up after this many consecutive failures (`None` = never give up).
    pub max_attempts: Option<u32>,
}

impl Default for BackoffPolicy {
    fn default() -> Self {
        Self {
            initial: Duration::from_secs(1),
            max: Duration::from_secs(60),
            multiplier: 2,
            stable_after: Duration::from_secs(60),
            max_attempts: Some(10),
        }
    }
}

/// Tracks consecutive failures and computes the next delay.
#[derive(Debug, Clone)]
pub struct Backoff {
    policy: BackoffPolicy,
    failures: u32,
}

impl Backoff {
    pub fn new(policy: BackoffPolicy) -> Self {
        Self {
            policy,
            failures: 0,
        }
    }

    pub fn failures(&self) -> u32 {
        self.failures
    }

    /// Delay for the `n`-th consecutive failure (1-based), capped at `max`.
    pub fn delay_for(&self, n: u32) -> Duration {
        if n == 0 {
            return Duration::ZERO;
        }
        let factor = u64::from(self.policy.multiplier.max(1)).saturating_pow(n - 1);
        let ms = (self.policy.initial.as_millis() as u64).saturating_mul(factor);
        Duration::from_millis(ms).min(self.policy.max)
    }

    /// Records a failure. Returns the delay before the next attempt, or `None`
    /// if the attempt limit is reached.
    pub fn on_failure(&mut self, ran_for: Duration) -> Option<Duration> {
        if ran_for >= self.policy.stable_after {
            self.failures = 0;
        }
        self.failures = self.failures.saturating_add(1);
        match self.policy.max_attempts {
            Some(max) if self.failures > max => None,
            _ => Some(self.delay_for(self.failures)),
        }
    }

    /// Clears the failure count (e.g. after a manual start or stop).
    pub fn reset(&mut self) {
        self.failures = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> BackoffPolicy {
        BackoffPolicy {
            initial: Duration::from_millis(500),
            max: Duration::from_secs(10),
            multiplier: 2,
            stable_after: Duration::from_secs(30),
            max_attempts: Some(6),
        }
    }

    #[test]
    fn grows_exponentially_and_caps() {
        let b = Backoff::new(policy());
        let got: Vec<u128> = (1..=8).map(|n| b.delay_for(n).as_millis()).collect();
        assert_eq!(got, vec![500, 1000, 2000, 4000, 8000, 10000, 10000, 10000]);
    }

    #[test]
    fn huge_attempt_numbers_do_not_overflow() {
        let b = Backoff::new(policy());
        assert_eq!(b.delay_for(u32::MAX), Duration::from_secs(10));
    }

    #[test]
    fn gives_up_after_max_attempts() {
        let mut b = Backoff::new(policy());
        for _ in 0..6 {
            assert!(b.on_failure(Duration::ZERO).is_some());
        }
        assert_eq!(b.on_failure(Duration::ZERO), None);
    }

    #[test]
    fn stable_run_resets_failures() {
        let mut b = Backoff::new(policy());
        b.on_failure(Duration::ZERO);
        b.on_failure(Duration::ZERO);
        assert_eq!(b.failures(), 2);
        let d = b.on_failure(Duration::from_secs(31)).unwrap();
        assert_eq!(b.failures(), 1);
        assert_eq!(d, Duration::from_millis(500));
    }

    #[test]
    fn unlimited_attempts() {
        let mut b = Backoff::new(BackoffPolicy {
            max_attempts: None,
            ..policy()
        });
        for _ in 0..1000 {
            assert!(b.on_failure(Duration::ZERO).is_some());
        }
        b.reset();
        assert_eq!(b.failures(), 0);
    }
}
