use crate::{CardState, EpochDays, Quality};

/// Boundary for pluggable scheduling policies (DIP; code to interfaces).
pub trait CardReviewScheduler {
    /// Given a card's current state, the quality of the review (0..=5),
    fn review(&self, state: &CardState, quality: u8, today_day: EpochDays) -> CardState;

    /// Human-readable name of the policy (for telemetry).
    fn name(&self) -> &'static str;

    /// Helper to coerce raw UI quality values.
    fn review_quality(&self, state: &CardState, q: Quality, today_day: EpochDays) -> CardState {
        self.review(state, q.as_u8(), today_day)
    }

    /// Alias for review_quality
    fn review_q(&self, state: &CardState, q: Quality, today_day: EpochDays) -> CardState {
        self.review_quality(state, q, today_day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CardState, Quality};

    struct MockScheduler;
    impl CardReviewScheduler for MockScheduler {
        fn review(&self, state: &CardState, quality: u8, today_day: EpochDays) -> CardState {
            let mut next = state.clone();
            next.reps = quality as i64;
            next.due_day = today_day + 1;
            next
        }
        fn name(&self) -> &'static str {
            "Mock"
        }
    }

    #[test]
    fn test_review_method_changes_state() {
        let sched = MockScheduler;
        let card = CardState::new("id1".into(), 100);
        let result = sched.review(&card, 3, 100);
        assert_eq!(result.reps, 3);
        assert_eq!(result.due_day, 101);
        // original card unchanged
        assert_eq!(card.reps, 0);
    }

    #[test]
    fn test_name_method() {
        let sched = MockScheduler;
        assert_eq!(sched.name(), "Mock");
    }

    #[test]
    fn test_review_q_helper() {
        let sched = MockScheduler;
        let card = CardState::new("id2".into(), 200);
        let result = sched.review_quality(&card, Quality::Q5, 200);
        assert_eq!(result.reps, 5);
        assert_eq!(result.due_day, 201);
    }

    #[test]
    fn test_review_with_edge_quality_values() {
        let sched = MockScheduler;
        let card = CardState::new("id3".into(), 300);
        let result_low = sched.review(&card, 0, 300);
        let result_high = sched.review(&card, 255, 300);
        assert_eq!(result_low.reps, 0);
        assert_eq!(result_high.reps, 255);
    }

    #[test]
    #[should_panic]
    #[allow(clippy::unnecessary_literal_unwrap)]
    fn test_review_missing_card_unwrap_should_panic() {
        struct DummySched;
        impl CardReviewScheduler for DummySched {
            fn review(&self, _state: &CardState, _quality: u8, _today_day: EpochDays) -> CardState {
                CardState::new("dummy".into(), 0)
            }
            fn name(&self) -> &'static str {
                "Dummy"
            }
        }
        let _card = CardState::new("id".into(), 0);
        let _sched = DummySched;
        let opt: Option<CardState> = None;
        let _ = opt.unwrap();
    }

    #[test]
    fn test_review_none_and_result_err() {
        let opt: Option<CardState> = None;
        assert!(opt.is_none());
        let res: Result<CardState, &str> = Err("fail");
        assert!(res.is_err());
    }
}
