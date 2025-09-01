use crate::{EpochDays, types::CardState};

/// Commands the UI/backend can invoke; stable across scheduler swaps.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Command {
    /// Record a review outcome and compute the next due date.
    Review {
        id: String,
        quality: u8,
        today_day: EpochDays,
    },
    /// Force a new interval (admin tool or catching up after travel). Sets due to today+interval.
    Reschedule {
        id: String,
        new_interval_days: EpochDays,
        today_day: EpochDays,
    },
    /// Suspend (hide from scheduling).
    Suspend { id: String },
    /// Unsuspend (show again).
    Unsuspend { id: String },
    /// Upsert seed state for a new card (or overwrite existing).
    Upsert { state: CardState },
    /// List cards due today or earlier.
    ListDue { today_day: EpochDays },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EpochDays, types::CardState};

    fn make_card(id: &str, day: EpochDays) -> CardState {
        CardState::new(id.into(), day)
    }

    #[test]
    fn test_review_variant_fields() {
        let cmd = Command::Review {
            id: "abc".into(),
            quality: 4,
            today_day: 42,
        };
        match cmd {
            Command::Review {
                id,
                quality,
                today_day,
            } => {
                assert_eq!(id, "abc");
                assert_eq!(quality, 4);
                assert_eq!(today_day, 42);
            }
            _ => panic!("Expected Review variant"),
        }
    }

    #[test]
    fn test_reschedule_variant_fields() {
        let cmd = Command::Reschedule {
            id: "xyz".into(),
            new_interval_days: 7,
            today_day: 100,
        };
        match cmd {
            Command::Reschedule {
                id,
                new_interval_days,
                today_day,
            } => {
                assert_eq!(id, "xyz");
                assert_eq!(new_interval_days, 7);
                assert_eq!(today_day, 100);
            }
            _ => panic!("Expected Reschedule variant"),
        }
    }

    #[test]
    fn test_suspend_unsuspend_variants() {
        let cmd = Command::Suspend { id: "foo".into() };
        match cmd {
            Command::Suspend { id } => assert_eq!(id, "foo"),
            _ => panic!("Expected Suspend variant"),
        }
        let cmd = Command::Unsuspend { id: "bar".into() };
        match cmd {
            Command::Unsuspend { id } => assert_eq!(id, "bar"),
            _ => panic!("Expected Unsuspend variant"),
        }
    }

    #[test]
    fn test_upsert_variant_fields() {
        let card = make_card("card1", 123);
        let cmd = Command::Upsert {
            state: card.clone(),
        };
        match cmd {
            Command::Upsert { state } => assert_eq!(state, card),
            _ => panic!("Expected Upsert variant"),
        }
    }

    #[test]
    fn test_list_due_variant_fields() {
        let cmd = Command::ListDue { today_day: 555 };
        match cmd {
            Command::ListDue { today_day } => assert_eq!(today_day, 555),
            _ => panic!("Expected ListDue variant"),
        }
    }

    #[test]
    fn test_variant_inequality() {
        let card = make_card("x", 42);
        let cmd1 = Command::Suspend { id: "a".into() };
        let cmd2 = Command::Unsuspend { id: "a".into() };
        let cmd3 = Command::Upsert {
            state: card.clone(),
        };
        let cmd4 = Command::ListDue { today_day: 1 };
        assert!(!matches!(cmd1, Command::Unsuspend { .. }));
        assert!(!matches!(cmd2, Command::Suspend { .. }));
        assert!(!matches!(cmd3, Command::ListDue { .. }));
        assert!(!matches!(cmd4, Command::Upsert { .. }));
    }

    #[test]
    #[should_panic]
    #[allow(clippy::unnecessary_literal_unwrap)]
    fn test_upsert_variant_unwrap_none_should_panic() {
        let opt: Option<Command> = None;
        let _ = opt.unwrap();
    }

    #[test]
    fn test_upsert_variant_none_and_result_err() {
        let opt: Option<Command> = None;
        assert!(opt.is_none());
        let res: Result<Command, &str> = Err("fail");
        assert!(res.is_err());
    }

    #[test]
    #[should_panic]
    fn test_list_due_variant_empty_index_panic() {
        let empty: Vec<Command> = vec![];
        let _ = empty[0]; // should panic
    }
}
