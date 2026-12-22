//! Startup reconciliation of turns that were interrupted by a process exit.
//!
//! A turn is written to the journal as `turn_start` / `user_message` ... and
//! closed by `turn_end`. If the host is killed while a model request or a tool
//! is in flight, the durable log ends without that terminal record: the UI
//! shows a turn that never finishes, `summary.failed` stays false and a resend
//! looks like a second active turn (I3-10).
//!
//! On startup — before any new turn can be accepted — every journal whose last
//! `turn_start` has no matching `turn_end` is closed with an
//! `assistant_attempt` (prefixed `interrupted:`) and `turn_end(error)`. The
//! transcript maps that marker to the official `message.failure.interrupted`
//! copy; `summary.failed` becomes true through the normal `TurnEnd(Error)`
//! projection. Unfinished tool calls have unknown outcomes, which the text
//! says explicitly.

use dshr_session::{SessionEvent, TurnEndReason, now_rfc3339};
use dshr_session_jsonl::SessionStore;

/// Prefix identifying an error written by startup reconciliation rather than
/// by a provider failure. The shell maps it to `interrupted`.
pub(crate) const INTERRUPTED_PREFIX: &str = "interrupted:";

/// The human-readable error stored in the synthetic `assistant_attempt`.
pub(crate) const INTERRUPTED_ERROR: &str = "interrupted: the Dark Harness process exited before this turn finished; unfinished tool calls have unknown outcomes";

/// Closes every journal that has an open turn. Returns the number of turns
/// that were closed.
///
/// Runs synchronously at `AppState::new`, i.e. once per process startup and
/// before the first request is served. It must not be called while turns are
/// running: the caller owns the single-writer window.
pub(crate) fn reconcile_interrupted_turns(store: &SessionStore) -> usize {
    let Ok(summaries) = store.list() else {
        return 0;
    };
    let mut closed = 0_usize;
    for summary in summaries {
        let Ok(mut session) = store.open(summary.id.as_str()) else {
            continue;
        };
        let mut open = None;
        for event in &session.events {
            match event {
                SessionEvent::TurnStart { turn, .. } => open = Some(turn.clone()),
                SessionEvent::TurnEnd { .. } => open = None,
                _ => {}
            }
        }
        let Some(turn) = open else {
            continue;
        };
        let seq = session.next_seq();
        let events = vec![
            SessionEvent::AssistantAttempt {
                seq,
                at: now_rfc3339(),
                turn: turn.clone(),
                error: INTERRUPTED_ERROR.to_owned(),
            },
            SessionEvent::TurnEnd {
                seq: seq + 1,
                at: now_rfc3339(),
                turn,
                reason: TurnEndReason::Error,
            },
        ];
        match store.append_batch(&mut session, events) {
            Ok(()) => closed += 1,
            Err(error) => {
                tracing::error!(
                    session_id = %summary.id,
                    %error,
                    "could not close an interrupted turn"
                );
            }
        }
    }
    closed
}

#[cfg(test)]
mod tests {
    use super::*;
    use dshr_core::TurnId;
    use dshr_llm::ContentBlock;
    use dshr_session::Session;

    fn store() -> (tempfile::TempDir, SessionStore) {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = SessionStore::new(dir.path().join("sessions"));
        (dir, store)
    }

    #[test]
    fn closes_an_open_turn_once_and_leaves_finished_turns_alone() {
        let (_dir, store) = store();
        let mut session = store.create("test", "test-model", "/tmp").expect("session");
        let turn = TurnId::new();
        let seq = session.next_seq();
        store
            .append_batch(
                &mut session,
                vec![
                    SessionEvent::TurnStart {
                        seq,
                        at: now_rfc3339(),
                        turn: turn.clone(),
                    },
                    SessionEvent::UserMessage {
                        seq: seq + 1,
                        at: now_rfc3339(),
                        turn: turn.clone(),
                        content: vec![ContentBlock::text("ping")],
                    },
                ],
            )
            .expect("append");

        let mut finished = store
            .create("test", "test-model", "/tmp")
            .expect("finished");
        let done_turn = TurnId::new();
        let seq = finished.next_seq();
        store
            .append_batch(
                &mut finished,
                vec![
                    SessionEvent::TurnStart {
                        seq,
                        at: now_rfc3339(),
                        turn: done_turn.clone(),
                    },
                    SessionEvent::TurnEnd {
                        seq: seq + 1,
                        at: now_rfc3339(),
                        turn: done_turn,
                        reason: TurnEndReason::Completed,
                    },
                ],
            )
            .expect("append");

        assert_eq!(reconcile_interrupted_turns(&store), 1);
        // Idempotent: the next startup sees no open turn.
        assert_eq!(reconcile_interrupted_turns(&store), 0);

        let reopened: Session = store.open(session.header.id.as_str()).expect("open");
        let tail: Vec<&SessionEvent> = reopened.events.iter().rev().take(2).collect();
        assert!(
            matches!(tail[1], SessionEvent::AssistantAttempt { error, .. } if error.starts_with(INTERRUPTED_PREFIX))
        );
        assert!(matches!(
            tail[0],
            SessionEvent::TurnEnd {
                reason: TurnEndReason::Error,
                ..
            }
        ));
        assert!(reopened.summary().failed);
        assert!(reopened.is_complete());

        let finished_after = store.open(finished.header.id.as_str()).expect("open");
        assert_eq!(
            finished_after.events.len(),
            3,
            "session_created + turn_start + turn_end"
        );
        assert!(finished_after.is_complete());
        assert!(!finished_after.summary().failed);
    }
}
