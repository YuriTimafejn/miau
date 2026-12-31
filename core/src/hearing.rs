//! Notices that the app stopped receiving the keyboard and the mouse, while the system
//! still sees them used. Only times are compared: never what was typed or pointed.

use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HearingChange {
    Lost,
    Back,
}

/// The system saw input this recently: the person is using the computer.
const IN_USE: Duration = Duration::from_secs(2);
/// The app gets each event a little after the system does.
const DELAY: Duration = Duration::from_secs(2);
/// Seconds of unheard use before it counts as a failure.
const UNHEARD_LIMIT: u32 = 60;

#[derive(Default)]
pub struct Hearing {
    unheard: u32,
}

impl Hearing {
    /// Call once a second. `system_idle` is the time since the system last saw input,
    /// `app_silence` the time since the app last received any.
    pub fn check(&mut self, system_idle: Duration, app_silence: Duration) -> Option<HearingChange> {
        if app_silence <= system_idle + DELAY {
            let lost = std::mem::take(&mut self.unheard) >= UNHEARD_LIMIT;
            return lost.then_some(HearingChange::Back);
        }
        // Past the limit the count stays there, so the failure is reported once.
        if system_idle >= IN_USE || self.unheard >= UNHEARD_LIMIT {
            return None;
        }
        self.unheard += 1;
        (self.unheard == UNHEARD_LIMIT).then_some(HearingChange::Lost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seconds(value: u64) -> Duration {
        Duration::from_secs(value)
    }

    // One check per second of a person using a computer that the app does not hear.
    fn unheard_use(hearing: &mut Hearing, checks: u64) -> Vec<HearingChange> {
        (0..checks)
            .filter_map(|second| hearing.check(seconds(0), seconds(10 + second)))
            .collect()
    }

    #[test]
    fn a_person_who_is_away_is_not_a_failure() {
        let mut hearing = Hearing::default();
        let changes: Vec<_> = (0..600)
            .filter_map(|second| hearing.check(seconds(second), seconds(second)))
            .collect();
        assert!(changes.is_empty());
    }

    #[test]
    fn input_that_the_app_receives_is_not_a_failure() {
        let mut hearing = Hearing::default();
        let changes: Vec<_> = (0..600)
            .filter_map(|_| hearing.check(seconds(0), seconds(1)))
            .collect();
        assert!(changes.is_empty());
    }

    #[test]
    fn a_minute_of_unheard_use_is_reported_once() {
        let mut hearing = Hearing::default();
        assert!(unheard_use(&mut hearing, 59).is_empty());
        assert_eq!(unheard_use(&mut hearing, 120), [HearingChange::Lost]);
    }

    #[test]
    fn pauses_without_use_do_not_count() {
        let mut hearing = Hearing::default();
        unheard_use(&mut hearing, 30);
        for second in 5..500 {
            assert_eq!(hearing.check(seconds(second), seconds(second + 100)), None);
        }
        assert_eq!(unheard_use(&mut hearing, 30), [HearingChange::Lost]);
    }

    #[test]
    fn hearing_again_starts_the_count_over() {
        let mut hearing = Hearing::default();
        unheard_use(&mut hearing, 59);
        assert_eq!(hearing.check(seconds(0), seconds(0)), None);
        assert!(unheard_use(&mut hearing, 59).is_empty());
    }

    #[test]
    fn the_return_of_input_is_reported_after_a_failure() {
        let mut hearing = Hearing::default();
        unheard_use(&mut hearing, 60);
        assert_eq!(
            hearing.check(seconds(0), seconds(0)),
            Some(HearingChange::Back)
        );
    }
}
