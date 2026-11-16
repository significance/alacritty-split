//! Two-step application quit: the first request arms a short confirmation window, a second
//! request inside it quits.

use std::time::{Duration, Instant};

/// How long a quit request stays armed.
pub const QUIT_CONFIRM_TIMEOUT: Duration = Duration::from_secs(3);

/// Message bar target used for the confirmation prompt.
pub const QUIT_CONFIRM_TARGET: &str = "alacritty_quit_confirm";

/// What the caller must do after a quit request.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum QuitDecision {
    /// Show the prompt; nothing exits.
    Arm,
    /// Quit the application.
    Exit,
}

/// Confirmation state machine, independent of windows and timers.
#[derive(Debug, Default)]
pub struct QuitConfirm {
    armed_until: Option<Instant>,
}

impl QuitConfirm {
    /// Handle a quit request at `now`.
    pub fn request(&mut self, now: Instant) -> QuitDecision {
        if self.is_armed(now) {
            self.armed_until = None;
            QuitDecision::Exit
        } else {
            self.armed_until = Some(now + QUIT_CONFIRM_TIMEOUT);
            QuitDecision::Arm
        }
    }

    /// Whether a request at `now` would quit.
    pub fn is_armed(&self, now: Instant) -> bool {
        self.armed_until.is_some_and(|deadline| now < deadline)
    }

    /// Disarm; returns whether a request was pending.
    pub fn cancel(&mut self) -> bool {
        self.armed_until.take().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_request_arms_second_within_timeout_exits() {
        let now = Instant::now();
        let mut confirm = QuitConfirm::default();
        assert_eq!(confirm.request(now), QuitDecision::Arm);
        assert!(confirm.is_armed(now + Duration::from_secs(1)));
        assert_eq!(confirm.request(now + Duration::from_secs(1)), QuitDecision::Exit);
        assert!(!confirm.is_armed(now + Duration::from_secs(1)));
    }

    #[test]
    fn request_after_timeout_arms_again() {
        let now = Instant::now();
        let mut confirm = QuitConfirm::default();
        confirm.request(now);
        let later = now + QUIT_CONFIRM_TIMEOUT;
        assert!(!confirm.is_armed(later));
        assert_eq!(confirm.request(later), QuitDecision::Arm);
    }

    #[test]
    fn cancel_disarms_without_stale_state() {
        let now = Instant::now();
        let mut confirm = QuitConfirm::default();
        assert!(!confirm.cancel());
        confirm.request(now);
        assert!(confirm.cancel());
        assert!(!confirm.is_armed(now));
        assert_eq!(confirm.request(now), QuitDecision::Arm);
    }
}
