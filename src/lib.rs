//! srs_core: a dependency-free, SOLID Rust core for spaced-repetition scheduling.
//!
//! This crate implements a clean set of interfaces plus a correct SM-2 scheduler
//! (the classic algorithm historically used by Anki). It's designed so you can
//! later swap in an FSRS implementation behind the same trait without touching
//! callers.
//!
//! The goal is to be embeddable in a serverless API (e.g., AWS Lambda via
//! `cargo-lambda`) *or* run locally in a CLI. This crate itself has **no
//! external dependencies**, which allows us to compile and test in restricted
//! environments and keep a tiny attack surface.
//!
//! # Design
//! - `Scheduler` trait models the scheduling policy boundary (DIP).
//! - `Sm2Scheduler` is a concrete policy implementing the SM-2 algorithm.
//! - `CardStore` abstracts persistence. We ship `MemoryStore` for tests.
//! - `Command` models use-cases (review, reschedule, suspend) so the API or CLI
//!   can be thin and stable.
//!
//! # Time representation
//! We avoid time crates. All dates are integer **days since Unix epoch**.

pub mod types;
pub use types::{CardState, EpochDays, Quality};

pub mod scheduler;
pub use scheduler::{CardReviewScheduler, Sm2Config, Sm2Scheduler};

pub mod store;
pub use store::{CardStore, MemoryStore};

pub mod commands;

#[cfg(test)]
mod tests {
    use super::{
        scheduler::{CardReviewScheduler, Sm2Config, Sm2Scheduler},
        types::{CardState, Quality},
    };

    #[test]
    fn sm2_good_good_good_intervals() {
        let sched = Sm2Scheduler::new(Sm2Config::default());
        let today = 20_000;
        let c0 = CardState::new("a".into(), today);
        let c1 = sched.review_quality(&c0, Quality::Q4, today);
        assert_eq!(c1.reps, 1);
        assert_eq!(c1.interval_days, 1);
        assert_eq!(c1.due_day, today + 1);
        assert!((c1.ease_factor - 2.5).abs() < 1e-9);

        let day2 = today + 1;
        let c2 = sched.review_quality(&c1, Quality::Q4, day2);
        assert_eq!(c2.reps, 2);
        assert_eq!(c2.interval_days, 6);
        assert_eq!(c2.due_day, day2 + 6);
        assert!((c2.ease_factor - 2.5).abs() < 1e-9);

        let day8 = day2 + 6;
        let c3 = sched.review_quality(&c2, Quality::Q4, day8);
        assert_eq!(c3.reps, 3);
        assert_eq!(c3.interval_days, (6.0_f64 * 2.5_f64).round() as i64);
        assert_eq!(c3.due_day, day8 + c3.interval_days);
        assert!((c3.ease_factor - 2.5).abs() < 1e-9);
    }

    #[test]
    fn sm2_lapse_resets_reps_and_sets_interval_one() {
        let sched = Sm2Scheduler::new(Sm2Config::default());
        let today = 20_000;
        let mut c = CardState::new("b".into(), today);
        // Pretend it already had some history
        c.reps = 5;
        c.interval_days = 30;
        c.ease_factor = 2.6;
        let next = sched.review(&c, 2, today); // Q2, lapse
        assert_eq!(next.reps, 0);
        assert_eq!(next.interval_days, 1);
        assert_eq!(next.due_day, today + 1);
        assert_eq!(next.lapses, c.lapses + 1);
        assert!(next.ease_factor >= 1.3);
    }

    #[test]
    fn reschedule_command_sets_due() {
        use super::commands::{execute, Command, CommandResult};
        use super::store::{CardStore, MemoryStore};
        let sched = Sm2Scheduler::new(Sm2Config::default());
        let today = 20_000;
        let c = CardState::new("c".into(), today);
        let mut store = MemoryStore::new();
        store.upsert(c);
        match execute(
            &sched,
            &mut store,
            Command::Reschedule {
                id: "c".into(),
                new_interval_days: 10,
                today_day: today,
            },
        ) {
            CommandResult::Card(updated) => {
                assert_eq!(updated.interval_days, 10);
                assert_eq!(updated.due_day, today + 10);
            }
            _ => panic!("unexpected result"),
        }
    }
}
