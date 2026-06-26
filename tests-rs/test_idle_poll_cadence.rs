//! Unit tests for the overlay arm of `input_poll_ms` — the client loop's input
//! poll cadence.
//!
//! The picker idle-churn fix relaxes the cadence for idle static overlays
//! (choosers / prompts) so they stop flooding the terminal with ~60fps cursor
//! hide/show churn while open and idle. These tests pin that decision — the one
//! branch that matters — so `cargo test` guards it (the render loop itself can't
//! be exercised headlessly). The other arms are pinned by
//! `test_keystroke_echo_window`.

use super::input_poll_ms;

/// The relaxed idle cadence the fix uses for an open static overlay.
fn relaxed() -> u64 {
    (crate::preview::PREVIEW_TTL.as_millis() as u64) / 4
}

#[test]
fn baseline_idle_keeps_60fps_cadence() {
    // No overlay open: the existing ~16ms (~60fps) idle cadence is unchanged.
    assert_eq!(input_poll_ms(false, false, None, false, false, false, 0, false), 16);
}

#[test]
fn idle_overlay_relaxes_cadence() {
    // An idle static overlay relaxes the cadence to ~PREVIEW_TTL/4, which stops
    // the ~60fps cursor-churn flood. It must be well above the 16ms flood cadence.
    let ms = input_poll_ms(false, false, None, false, false, false, 0, true);
    assert_eq!(ms, relaxed());
    assert!(ms > 16, "relaxed cadence must exceed the 16ms flood cadence, got {}", ms);
    assert!(ms >= 300, "expected a relaxed (>=300ms) idle cadence, got {}", ms);
}

#[test]
fn latency_sensitive_states_take_precedence_over_idle_overlay() {
    // Even with an overlay open, latency-critical states must win so the fix
    // leaves those paths byte-for-byte unchanged.
    assert_eq!(input_poll_ms(true,  false, None, false, false, false, 0, true), 1, "pending paste");
    assert_eq!(input_poll_ms(false, true,  None, false, false, false, 0, true), 0, "frame in hand");
    // A keystroke echo window that has not expired keeps the 1ms poll.
    assert_eq!(input_poll_ms(false, false, Some(0), false, false, false, 0, true), 1, "echo pending");
    assert_eq!(input_poll_ms(false, false, None, true,  false, false, 0, true), 5, "dump in flight");
    assert_eq!(input_poll_ms(false, false, None, false, true,  false, 0, true), 0, "force dump");
    // Actively typing in a prompt stays responsive (10ms path), not relaxed.
    assert_eq!(input_poll_ms(false, false, None, false, false, true,  0, true), 10, "typing");
}
