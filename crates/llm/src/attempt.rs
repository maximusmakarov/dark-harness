//! Per-attempt progress reported by the HTTP adapters.
//!
//! A model request can spend most of its wall clock waiting for response
//! headers or sleeping between retries. Without a signal the agent loop looks
//! identical to a hung process. Adapters therefore emit these events through a
//! callback carried on [`crate::Request::progress`]; the callback is local
//! plumbing and is never serialized to a provider.
//!
//! Failure texts are short, classified and free of credentials or response
//! bodies: they end up in the live SSE feed and the UI.

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::retry::{RetryCode, RetryMode};

/// Default wall-clock wait for the response headers of one HTTP attempt.
///
/// Before I3 the reqwest client had a 120 s *total* timeout and the retry plan
/// allowed six attempts, so a hung provider stayed silent for ~12 minutes.
/// With this per-attempt bound, the default retry plan and the idle timeout
/// below the whole request fails in at most ~167 s (≤180 s, I3-02): six
/// attempts × 20 s + jitter-maximized backoff (17.05 s) + one 30 s idle tail.
/// The UI sees an `attempt`/`heartbeat` signal immediately instead of silence.
pub const DEFAULT_ATTEMPT_TIMEOUT: Duration = Duration::from_secs(20);

/// Default maximum silence between two chunks *after* the response headers
/// arrived. The timeout is reset by every chunk, so a long stream that keeps
/// producing data is never cut; a stalled one fails with an explicit message.
///
/// It is part of the worst-case terminal budget: the last attempt may receive
/// its headers and then stall for this long before the error is terminal.
pub const DEFAULT_STREAM_IDLE_TIMEOUT: Duration = Duration::from_secs(30);

/// One classified attempt failure, with stable code and a secret-free text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttemptFailure {
    pub code: String,
    pub message: String,
}

/// Progress of one logical model request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttemptEvent {
    /// An HTTP attempt is about to be sent. `max_attempts` is 0 when the
    /// policy is `always` (unbounded retries). `deadline_ms` is the unix epoch
    /// millisecond at which this attempt's header wait gives up.
    Attempt {
        attempt: u32,
        max_attempts: u32,
        deadline_ms: u64,
    },
    /// Retry number `retry` (1-based) was scheduled after a failure.
    Retry {
        retry: u32,
        max_retries: u32,
        mode: RetryMode,
        delay: Duration,
        /// The provider's `Retry-After`, before the policy clamp.
        retry_after: Option<Duration>,
        code: RetryCode,
        message: String,
    },
    /// The scheduled retry attempt is starting.
    RetryStarted { retry: u32 },
    /// Response headers arrived; the body is being streamed. From here on
    /// `idle_timeout` bounds the pause between chunks, not the whole stream.
    Streaming {
        attempt: u32,
        max_attempts: u32,
        idle_timeout: Duration,
    },
    /// No attempts are left: the request is about to fail.
    Failed {
        retry: u32,
        max_retries: u32,
        mode: RetryMode,
        code: RetryCode,
        message: String,
    },
}

/// Callback carrying [`AttemptEvent`]s from an adapter to the agent loop.
///
/// Equality deliberately ignores the callback: [`crate::Request`] remains
/// comparable for tests, and two requests that differ only in local progress
/// plumbing describe the same model call.
type AttemptCallbackFn = dyn Fn(&AttemptEvent) + Send + Sync;

#[derive(Clone, Default)]
pub struct AttemptCallback(Option<Arc<AttemptCallbackFn>>);

impl fmt::Debug for AttemptCallback {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AttemptCallback(..)")
    }
}

impl PartialEq for AttemptCallback {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl AttemptCallback {
    #[must_use]
    pub fn new(callback: impl Fn(&AttemptEvent) + Send + Sync + 'static) -> Self {
        Self(Some(Arc::new(callback)))
    }

    /// Reports one event; a callback panic is the caller's bug and is not
    /// swallowed, but an absent callback is the normal no-observer case.
    pub fn emit(&self, event: &AttemptEvent) {
        if let Some(callback) = &self.0 {
            callback(event);
        }
    }
}

/// Unix epoch milliseconds for UI deadlines.
#[must_use]
pub fn unix_ms_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| u64::try_from(duration.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

/// Milliseconds of a duration, saturating instead of wrapping.
#[must_use]
pub fn duration_ms(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn a_callback_receives_events_and_request_equality_ignores_it() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&seen);
        let callback = AttemptCallback::new(move |event| {
            sink.lock().expect("lock").push(event.clone());
        });
        let event = AttemptEvent::Attempt {
            attempt: 1,
            max_attempts: 6,
            deadline_ms: 10,
        };
        callback.emit(&event);
        assert_eq!(seen.lock().expect("lock").as_slice(), &[event]);
        assert_eq!(AttemptCallback::default(), AttemptCallback::new(|_| {}));
    }

    #[test]
    fn timeout_defaults_are_bounded() {
        assert_eq!(DEFAULT_ATTEMPT_TIMEOUT, Duration::from_secs(20));
        assert_eq!(DEFAULT_STREAM_IDLE_TIMEOUT, Duration::from_secs(30));
        assert!(unix_ms_now() > 1_700_000_000_000);
        assert_eq!(duration_ms(Duration::from_millis(42)), 42);
    }
}
