//! Engine lifecycle state machine.
//!
//! The supervisor only changes state through [`transition`], so every allowed
//! move is listed (and tested) in one place.

use serde::Serialize;
use std::fmt;

/// Lifecycle state of the storage engine process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EngineState {
    /// No process; nothing scheduled.
    Stopped,
    /// Process spawned, waiting for the first successful health check.
    Starting,
    /// Process answers health checks.
    Running,
    /// Process is alive but recent health checks failed.
    Unhealthy,
    /// Graceful shutdown in progress.
    Stopping,
    /// Process exited unexpectedly (or could not be started). A restart may be scheduled.
    Crashed,
}

impl EngineState {
    /// True while an engine process exists (or is being created).
    pub fn has_process(self) -> bool {
        matches!(
            self,
            EngineState::Starting
                | EngineState::Running
                | EngineState::Unhealthy
                | EngineState::Stopping
        )
    }
}

impl fmt::Display for EngineState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            EngineState::Stopped => "stopped",
            EngineState::Starting => "starting",
            EngineState::Running => "running",
            EngineState::Unhealthy => "unhealthy",
            EngineState::Stopping => "stopping",
            EngineState::Crashed => "crashed",
        };
        f.write_str(s)
    }
}

/// Something that happened to the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineEvent {
    /// A start was requested (by the user or by the auto-restart timer).
    Start,
    /// A health check succeeded.
    HealthOk,
    /// A health check failed but the process is still alive.
    HealthFailed,
    /// A stop was requested.
    Stop,
    /// The process exited (or failed to spawn / was killed after failing health checks).
    Exited,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("invalid engine transition: {event:?} while {from}")]
pub struct InvalidTransition {
    pub from: EngineState,
    pub event: EngineEvent,
}

/// Returns the next state, or an error if `event` is not valid in `from`.
pub fn transition(from: EngineState, event: EngineEvent) -> Result<EngineState, InvalidTransition> {
    use EngineEvent as E;
    use EngineState as S;
    let next = match (from, event) {
        (S::Stopped | S::Crashed, E::Start) => S::Starting,

        (S::Starting | S::Running | S::Unhealthy, E::HealthOk) => S::Running,
        // A failed probe while starting is normal (the port is not open yet): stay Starting.
        (S::Starting, E::HealthFailed) => S::Starting,
        (S::Running | S::Unhealthy, E::HealthFailed) => S::Unhealthy,

        (S::Starting | S::Running | S::Unhealthy, E::Stop) => S::Stopping,
        (S::Stopping, E::Stop) => S::Stopping,
        // Stopping a crashed engine cancels any pending restart.
        (S::Stopped | S::Crashed, E::Stop) => S::Stopped,

        (S::Starting | S::Running | S::Unhealthy, E::Exited) => S::Crashed,
        (S::Stopping, E::Exited) => S::Stopped,

        // Late health results after a stop was requested are ignored.
        (S::Stopping, E::HealthOk | E::HealthFailed) => S::Stopping,

        _ => return Err(InvalidTransition { from, event }),
    };
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use EngineEvent as E;
    use EngineState as S;

    #[test]
    fn happy_path_start_run_stop() {
        let mut s = S::Stopped;
        for (ev, want) in [
            (E::Start, S::Starting),
            (E::HealthFailed, S::Starting),
            (E::HealthOk, S::Running),
            (E::Stop, S::Stopping),
            (E::Exited, S::Stopped),
        ] {
            s = transition(s, ev).unwrap();
            assert_eq!(s, want, "after {ev:?}");
        }
    }

    #[test]
    fn unhealthy_recovers_or_crashes() {
        let s = transition(S::Running, E::HealthFailed).unwrap();
        assert_eq!(s, S::Unhealthy);
        assert_eq!(transition(s, E::HealthOk).unwrap(), S::Running);
        assert_eq!(transition(s, E::Exited).unwrap(), S::Crashed);
        assert_eq!(transition(s, E::Stop).unwrap(), S::Stopping);
    }

    #[test]
    fn crash_then_restart() {
        for from in [S::Starting, S::Running, S::Unhealthy] {
            assert_eq!(transition(from, E::Exited).unwrap(), S::Crashed);
        }
        assert_eq!(transition(S::Crashed, E::Start).unwrap(), S::Starting);
        assert_eq!(transition(S::Crashed, E::Stop).unwrap(), S::Stopped);
    }

    #[test]
    fn invalid_transitions_are_rejected() {
        for (from, ev) in [
            (S::Stopped, E::HealthOk),
            (S::Stopped, E::Exited),
            (S::Running, E::Start),
            (S::Starting, E::Start),
            (S::Stopping, E::Start),
            (S::Crashed, E::HealthOk),
            (S::Crashed, E::Exited),
        ] {
            let err = transition(from, ev).unwrap_err();
            assert_eq!(err, InvalidTransition { from, event: ev });
        }
    }

    #[test]
    fn stop_is_idempotent() {
        assert_eq!(transition(S::Stopped, E::Stop).unwrap(), S::Stopped);
        assert_eq!(transition(S::Stopping, E::Stop).unwrap(), S::Stopping);
    }

    #[test]
    fn has_process_matches_states() {
        assert!(!S::Stopped.has_process());
        assert!(!S::Crashed.has_process());
        assert!(S::Starting.has_process());
        assert!(S::Running.has_process());
        assert!(S::Unhealthy.has_process());
        assert!(S::Stopping.has_process());
    }

    #[test]
    fn serializes_camel_case() {
        assert_eq!(
            serde_json::to_string(&S::Unhealthy).unwrap(),
            "\"unhealthy\""
        );
    }
}
