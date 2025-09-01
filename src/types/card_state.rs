use crate::EpochDays;

/// In-memory representation of a card's scheduling state.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub struct CardState {
    pub id: String,
    /// Number of consecutive successful reviews (q >= 3).
    pub reps: EpochDays,
    /// Days between now and next review.
    pub interval_days: EpochDays,
    /// Ease factor (EF) as per SM-2, min 1.3.
    pub ease_factor: f64,
    /// Due day (epoch days).
    pub due_day: EpochDays,
    /// Number of lapses (q < 3) historically observed.
    pub lapses: u32,
    /// Whether the card is suspended (won't be scheduled).
    pub suspended: bool,
}

impl CardState {
    pub fn new(id: String, today_day: EpochDays) -> Self {
        Self {
            id,
            reps: 0,
            interval_days: 0,
            ease_factor: 2.5,
            due_day: today_day,
            lapses: 0,
            suspended: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_card_state_new() {
        let card = CardState::new("test_card".into(), 20_000);
        assert_eq!(card.id, "test_card");
    }

    #[test]
    fn test_card_state_creation() {
        let card = CardState::new("test_card".into(), 20_000);
        assert_eq!(card.id, "test_card");
        assert_eq!(card.due_day, 20_000);
    }

    #[test]
    fn test_card_state_default_values() {
        let card = CardState::new("test_card".into(), 20_000);
        assert_eq!(card.reps, 0);
        assert_eq!(card.interval_days, 0);
        assert_eq!(card.ease_factor, 2.5);
        assert_eq!(card.lapses, 0);
        assert!(!card.suspended);
    }

    #[test]
    fn test_card_state_custom_values() {
        let mut card = CardState::new("test_card".into(), 20_000);
        card.reps = 5;
        card.interval_days = 10;
        card.ease_factor = 2.0;
        card.lapses = 1;
        card.suspended = true;

        assert_eq!(card.reps, 5);
        assert_eq!(card.interval_days, 10);
        assert_eq!(card.ease_factor, 2.0);
        assert_eq!(card.lapses, 1);
        assert!(card.suspended);
    }

    #[test]
    #[should_panic]
    #[allow(clippy::unnecessary_literal_unwrap)]
    fn test_card_state_new_none_unwrap_should_panic() {
        let opt: Option<CardState> = None;
        let _ = opt.unwrap();
    }

    #[test]
    fn test_card_state_new_none_and_result_err() {
        let opt: Option<CardState> = None;
        assert!(opt.is_none());
        let res: Result<CardState, &str> = Err("fail");
        assert!(res.is_err());
    }

    #[test]
    #[should_panic]
    fn test_card_state_vec_empty_index_panic() {
        let empty: Vec<CardState> = vec![];
        let _ = empty[0]; // should panic
    }
}
