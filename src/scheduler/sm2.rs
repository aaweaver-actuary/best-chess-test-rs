//! SM-2 scheduler implementation.
use super::card_review_scheduler::CardReviewScheduler;
use crate::{CardState, EpochDays, Quality};

/// Default minimum ease factor for SM-2.
pub const DEFAULT_MIN_EASE_FACTOR: f64 = 1.3;

/// Default first interval for SM-2.
pub const DEFAULT_FIRST_INTERVAL: u32 = 1;

/// Default second interval for SM-2.
pub const DEFAULT_SECOND_INTERVAL: u32 = 6;

/// Default lapse interval for SM-2.
pub const DEFAULT_LAPSE_INTERVAL: u32 = 1;

/// Default reset repetitions on lapse for SM-2.
pub const DEFAULT_RESET_REPS_ON_LAPSE: bool = true;

/// Configuration for SM-2.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug)]
pub struct Sm2Config {
    /// Minimum ease factor allowed by SM-2 (recommended 1.3)
    pub min_ease_factor: f64,
    /// The first successful interval in days (commonly 1)
    pub first_interval: u32,
    /// The second successful interval in days (commonly 6)
    pub second_interval: u32,
    /// The interval for lapsed cards (default 1)
    pub lapse_interval: u32,
    /// Whether to reset repetitions on lapse (default true)
    pub reset_reps_on_lapse: bool,
}

impl Default for Sm2Config {
    fn default() -> Self {
        Self {
            min_ease_factor: DEFAULT_MIN_EASE_FACTOR,
            first_interval: DEFAULT_FIRST_INTERVAL,
            second_interval: DEFAULT_SECOND_INTERVAL,
            lapse_interval: DEFAULT_LAPSE_INTERVAL,
            reset_reps_on_lapse: DEFAULT_RESET_REPS_ON_LAPSE,
        }
    }
}

/// Concrete SM-2 scheduler.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Sm2Scheduler {
    cfg: Sm2Config,
}

impl Sm2Scheduler {
    pub fn new(cfg: Sm2Config) -> Self {
        Self { cfg }
    }

    /// SuperMemo ease factor update.
    /// EF' = EF + (0.1 - (5 - q) * (0.08 + (5 - q) * 0.02))
    fn update_ease(&self, ef: f64, q: Quality) -> f64 {
        let dq = (5 - q.as_u8()) as f64;
        let mut new_ef = ef + (0.1 - dq * (0.08 + dq * 0.02));
        if new_ef < self.cfg.min_ease_factor {
            new_ef = self.cfg.min_ease_factor;
        }
        new_ef
    }
}

impl CardReviewScheduler for Sm2Scheduler {
    fn review(&self, state: &CardState, quality: u8, today_day: EpochDays) -> CardState {
        let q = Quality::from_u8_clamped(quality);
        let mut next = state.clone();
        // Update ease first (SM-2 derives EF from the response quality)
        next.ease_factor = self.update_ease(state.ease_factor, q);

        if q.is_lapsed() {
            next.reps = if self.cfg.reset_reps_on_lapse {
                0
            } else {
                state.reps
            };
            next.lapses += 1;
            next.interval_days = self.cfg.lapse_interval.max(1) as i64;
            next.due_day = today_day + next.interval_days;
            return next;
        }

        // Successful recall
        match state.reps {
            0 => {
                next.reps = 1;
                next.interval_days = self.cfg.first_interval as i64;
            }
            1 => {
                next.reps = 2;
                next.interval_days = self.cfg.second_interval as i64;
            }
            _ => {
                next.reps = state.reps + 1;
                let raw = (state.interval_days as f64) * next.ease_factor;
                next.interval_days = raw.round().max(1.0) as i64;
            }
        }
        next.due_day = today_day + next.interval_days;
        next
    }

    fn name(&self) -> &'static str {
        "SM-2"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{CardState, Quality};

    fn default_card(today: EpochDays) -> CardState {
        CardState::new("test_card".into(), today)
    }

    fn make_default_scheduler() -> Sm2Scheduler {
        Sm2Scheduler::new(Sm2Config::default())
    }

    #[test]
    fn test_default_scheduler_has_expected_attribute_values() {
        let sched = make_default_scheduler();
        assert_eq!(sched.cfg.min_ease_factor, DEFAULT_MIN_EASE_FACTOR);
        assert_eq!(sched.cfg.first_interval, DEFAULT_FIRST_INTERVAL);
        assert_eq!(sched.cfg.second_interval, DEFAULT_SECOND_INTERVAL);
    }

    #[test]
    fn test_update_ease_factor_regular_and_minimum() {
        let cfg = Sm2Config {
            min_ease_factor: 1.5,
            ..Default::default()
        };
        let sched = Sm2Scheduler::new(cfg);
        // High quality should increase EF
        let ef = sched.update_ease(2.5, Quality::Q5);
        assert!(ef > 2.5);
        // Low quality should decrease EF, but not below min_ease_factor
        let ef_low = sched.update_ease(2.0, Quality::Q0);
        assert_eq!(ef_low, cfg.min_ease_factor);
    }

    #[test]
    fn test_lapse_resets_reps_and_sets_interval_one() {
        let sched = make_default_scheduler();
        let today = 1000;
        let mut card = default_card(today);
        card.reps = 3;
        card.lapses = 1;
        card.interval_days = 10;
        card.ease_factor = 2.5;
        let result = sched.review(&card, 2, today);
        assert_eq!(result.reps, 0);
        assert_eq!(result.lapses, 2);
        assert_eq!(result.interval_days, 1);
        assert_eq!(result.due_day, today + 1);
        assert!(result.ease_factor < card.ease_factor);
    }

    #[test]
    fn test_first_successful_recall() {
        let sched = make_default_scheduler();
        let today = 2000;
        let card = default_card(today);
        let result = sched.review(&card, 4, today);
        assert_eq!(result.reps, 1);
        assert_eq!(result.interval_days, sched.cfg.first_interval as i64);
        assert_eq!(result.due_day, today + sched.cfg.first_interval as i64);
    }

    #[test]
    fn test_second_successful_recall() {
        let sched = make_default_scheduler();
        let today = 3000;
        let mut card = default_card(today);
        card.reps = 1;
        card.interval_days = sched.cfg.first_interval as i64;
        let result = sched.review(&card, 5, today);
        assert_eq!(result.reps, 2);
        assert_eq!(result.interval_days, sched.cfg.second_interval as i64);
        assert_eq!(result.due_day, today + sched.cfg.second_interval as i64);
    }

    #[test]
    fn test_subsequent_successful_recall_interval_and_ease() {
        let sched = make_default_scheduler();
        let today = 4000;
        let mut card = default_card(today);
        card.reps = 2;
        card.interval_days = 6;
        card.ease_factor = 2.0;
        let result = sched.review(&card, 4, today);
        assert_eq!(result.reps, 3);
        // interval_days should be rounded and at least 1
        assert_eq!(
            result.interval_days,
            (6.0 * result.ease_factor).round().max(1.0) as i64
        );
        assert_eq!(result.due_day, today + result.interval_days);
    }

    #[test]
    fn test_quality_clamping_and_edge_cases() {
        let sched = make_default_scheduler();
        let today = 5000;
        let card = default_card(today);
        // Quality below 0 should clamp to Q0 (lapse)
        let result = sched.review(&card, 255, today); // clamps to Q5
        assert_eq!(result.reps, 1);
        let result = sched.review(&card, 0, today); // clamps to Q0
        assert_eq!(result.reps, 0);
        // Quality above 5 should clamp to Q5
        let result = sched.review(&card, 10, today);
        assert_eq!(result.reps, 1);
    }

    #[test]
    fn test_name() {
        let sched = make_default_scheduler();
        assert_eq!(sched.name(), "SM-2");
    }

    #[test]
    fn ef_clamps_and_intervals_progress() {
        let cfg = Sm2Config {
            min_ease_factor: 1.3,
            first_interval: 1,
            second_interval: 6,
            lapse_interval: 1,
            reset_reps_on_lapse: true,
        };
        let sched = Sm2Scheduler::new(cfg);
        let today = 20_000;
        let c0 = CardState::new("x".into(), today);

        // Fail hard to drive EF down:
        let c1 = sched.review(&c0, 0, today);
        assert!(c1.ease_factor >= cfg.min_ease_factor);
        assert_eq!(c1.interval_days, cfg.lapse_interval as i64);

        // Two successes should hit first & second intervals exactly:
        let c2 = sched.review(&c1, 4, today + cfg.lapse_interval as i64);
        assert_eq!(c2.interval_days, cfg.first_interval as i64);
        let c3 = sched.review(&c2, 4, c2.due_day);
        assert_eq!(c3.interval_days, cfg.second_interval as i64);
    }
}
